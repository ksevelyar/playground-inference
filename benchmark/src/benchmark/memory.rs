use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

struct MemorySource {
    memory_info: PathBuf,
    gpu: Option<Gpu>,
}

struct Gpu {
    device: PathBuf,
    identity: String,
    total: u64,
}

#[derive(Default)]
struct MemoryPeaks {
    ram: Option<(u64, u64)>,
    vram: Option<(u64, u64)>,
}

impl MemorySource {
    fn discover(memory_info: PathBuf, drm: &Path) -> Self {
        let gpu = fs::read_dir(drm)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name();
                let name = name.to_str()?;
                let suffix = name.strip_prefix("card")?;
                if suffix.is_empty() || !suffix.bytes().all(|byte| byte.is_ascii_digit()) {
                    return None;
                }
                let device = entry.path().join("device");
                if fs::read_to_string(device.join("vendor")).ok()?.trim() != "0x1002" {
                    return None;
                }
                let total = fs::read_to_string(device.join("mem_info_vram_total"))
                    .ok()?
                    .trim()
                    .parse()
                    .ok()?;
                if total == 0 {
                    return None;
                }
                let identity = device
                    .canonicalize()
                    .ok()?
                    .file_name()?
                    .to_str()?
                    .to_owned();
                Some(Gpu {
                    device,
                    identity,
                    total,
                })
            })
            .max_by(|a, b| {
                a.total
                    .cmp(&b.total)
                    .then_with(|| a.identity.cmp(&b.identity))
            });
        Self { memory_info, gpu }
    }

    fn sample(&self, peaks: &mut MemoryPeaks) {
        if let Ok(info) = fs::read_to_string(&self.memory_info) {
            let value = |key: &str| {
                info.lines().find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    if name != key {
                        return None;
                    }
                    value
                        .split_whitespace()
                        .next()?
                        .parse::<u64>()
                        .ok()?
                        .checked_mul(1024)
                })
            };
            if let Some((used, total)) = value("MemTotal").and_then(|total| {
                total
                    .checked_sub(value("MemAvailable")?)
                    .map(|used| (used, total))
            }) {
                update_peak(&mut peaks.ram, used, total);
            }
        }
        if let Some(gpu) = &self.gpu
            && let Some(used) = fs::read_to_string(gpu.device.join("mem_info_vram_used"))
                .ok()
                .and_then(|value| value.trim().parse().ok())
        {
            update_peak(&mut peaks.vram, used, gpu.total);
        }
    }
}

fn update_peak(peak: &mut Option<(u64, u64)>, used: u64, total: u64) {
    if peak.is_none_or(|(previous, _)| used > previous) {
        *peak = Some((used, total));
    }
}

pub struct MemoryMonitor {
    stop: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

impl MemoryMonitor {
    pub fn start() -> Self {
        let source =
            MemorySource::discover(PathBuf::from("/proc/meminfo"), Path::new("/sys/class/drm"));
        let (stop, mut stopped) = oneshot::channel();
        let task = tokio::spawn(async move {
            let mut peaks = MemoryPeaks::default();
            let mut interval = tokio::time::interval(Duration::from_secs(1));
            loop {
                tokio::select! {
                    _ = interval.tick() => source.sample(&mut peaks),
                    _ = &mut stopped => break,
                }
            }
            source.sample(&mut peaks);
            print_peak("peak_ram_used", peaks.ram);
            if let Some(gpu) = &source.gpu {
                println!("vram_device: {}", gpu.identity);
            }
            print_peak("peak_vram_used", peaks.vram);
        });
        Self { stop, task }
    }

    pub async fn stop(self) {
        let _ = self.stop.send(());
        let _ = self.task.await;
    }
}

fn print_peak(name: &str, peak: Option<(u64, u64)>) {
    if let Some((used, total)) = peak {
        const GIB: u64 = 1024 * 1024 * 1024;
        println!(
            "{name}: {}.{} GiB / {}.{} GiB",
            used / GIB,
            used % GIB * 10 / GIB,
            total / GIB,
            total % GIB * 10 / GIB
        );
    } else {
        println!("{name}: unavailable");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_largest_amd_gpu_and_tracks_peaks() {
        let root = tempfile::tempdir().unwrap();
        let meminfo = root.path().join("meminfo");
        let drm = root.path().join("drm");
        for (card, vendor, total, used) in [
            ("card0", "0x1002", "512", "100"),
            ("card1", "0x1002", "4096", "1000"),
            ("card2", "0x10de", "8192", "2000"),
        ] {
            let device = drm.join(card).join("device");
            fs::create_dir_all(&device).unwrap();
            fs::write(device.join("vendor"), vendor).unwrap();
            fs::write(device.join("mem_info_vram_total"), total).unwrap();
            fs::write(device.join("mem_info_vram_used"), used).unwrap();
        }
        fs::write(&meminfo, "MemTotal: 1000 kB\nMemAvailable: 400 kB\n").unwrap();
        let source = MemorySource::discover(meminfo.clone(), &drm);
        assert_eq!(source.gpu.as_ref().unwrap().total, 4096);
        let mut peaks = MemoryPeaks::default();
        source.sample(&mut peaks);
        fs::write(&meminfo, "MemTotal: 1000 kB\nMemAvailable: 700 kB\n").unwrap();
        fs::write(drm.join("card1/device/mem_info_vram_used"), "2000").unwrap();
        source.sample(&mut peaks);
        assert_eq!(peaks.ram, Some((600 * 1024, 1000 * 1024)));
        assert_eq!(peaks.vram, Some((2000, 4096)));
    }

    #[test]
    fn missing_counters_are_unavailable() {
        let root = tempfile::tempdir().unwrap();
        let source = MemorySource::discover(root.path().join("missing"), root.path());
        let mut peaks = MemoryPeaks::default();
        source.sample(&mut peaks);
        assert!(peaks.ram.is_none());
        assert!(peaks.vram.is_none());
    }
}
