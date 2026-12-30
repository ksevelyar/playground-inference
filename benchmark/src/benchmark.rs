mod memory;
mod process;
mod provider;

use self::memory::MemoryMonitor;
use self::process::Process;
use self::provider::{load_llama_model, wait_for_server};
use clap::Parser;
use std::error::Error;
use std::fs;
use std::io;
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::Command;

#[derive(Parser)]
struct Arguments {
    provider: String,
    benchmark: String,
    #[arg(long)]
    model: String,
}

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn find_repository_root() -> Result<PathBuf> {
    let current = std::env::current_dir()?;
    current
        .ancestors()
        .find(|path| path.join("flake.nix").is_file() && path.join("benchmark/tasks").is_dir())
        .map(Path::to_path_buf)
        .ok_or_else(|| "run benchmark from the repository or one of its subdirectories".into())
}

fn copy_starter(source: &Path, destination: &Path, root: bool) -> io::Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        if root && (name == "target" || name == "dist") {
            continue;
        }
        let file_type = entry.file_type()?;
        let target = destination.join(name);
        if file_type.is_dir() {
            fs::create_dir(&target)?;
            copy_starter(&entry.path(), &target, false)?;
        } else if file_type.is_file() {
            fs::copy(entry.path(), target)?;
        } else {
            return Err(io::Error::other(format!(
                "unsupported starter file: {}",
                entry.path().display()
            )));
        }
    }
    Ok(())
}

async fn initialize_workspace(workspace: &Path) -> Result<()> {
    for arguments in [
        &["init", "--quiet"][..],
        &["add", "--all"][..],
        &["commit", "--quiet", "-m", "Initial starter"][..],
    ] {
        let output = Command::new("git")
            .current_dir(workspace)
            .args(arguments)
            .output()
            .await?;
        if !output.status.success() {
            return Err(format!(
                "git {} failed: {}",
                arguments.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            )
            .into());
        }
    }
    Ok(())
}

fn print_report(output: &[u8]) -> Result<()> {
    let report: serde_json::Value = serde_json::from_slice(output)?;
    let fields = report
        .as_object()
        .ok_or("Shodan result is not a JSON object")?;
    for (name, value) in fields
        .iter()
        .filter(|(name, _)| *name != "final_message")
        .chain(fields.get_key_value("final_message"))
    {
        match value {
            serde_json::Value::String(text) => println!("{name}: {text}"),
            serde_json::Value::Number(duration)
                if name == "duration" || name == "provider_duration" =>
            {
                let seconds = duration.as_f64().expect("JSON numbers convert to f64");
                let seconds = Duration::try_from_secs_f64(seconds.floor())?.as_secs();
                if seconds > 60 {
                    println!("{name}: {}m {}s", seconds / 60, seconds % 60);
                } else {
                    println!("{name}: {seconds}s");
                }
            }
            serde_json::Value::Number(rate) if name == "output_tokens_per_second" => {
                let rate = rate.as_f64().expect("JSON numbers convert to f64");
                println!("{name}: {rate:.1}");
            }
            _ => println!("{name}: {value}"),
        }
    }
    Ok(())
}

async fn start_provider(
    arguments: &Arguments,
    root: &Path,
    run_directory: &Path,
    log: &fs::File,
) -> Result<Option<Process>> {
    let (command, address) = match arguments.provider.as_str() {
        "llama" => ("rocm-server", "127.0.0.1:8080"),
        "radiance" => ("radiance-server", "127.0.0.1:8000"),
        "strata" => ("strata-server", "127.0.0.1:18080"),
        _ => return Ok(None),
    };
    let address: SocketAddr = address.parse()?;
    let listener = TcpListener::bind(address).map_err(|error| {
        format!(
            "cannot start {}: {address} is unavailable: {error}",
            arguments.provider
        )
    })?;
    drop(listener);
    let mut command = Command::new(command);
    command
        .current_dir(root)
        .env("BENCHMARK_RUN_DIRECTORY", run_directory)
        .stdout(Stdio::from(log.try_clone()?))
        .stderr(Stdio::from(log.try_clone()?));
    let mut server = Process::start(&mut command)?;
    wait_for_server(&mut server, address).await?;
    if arguments.provider == "llama" {
        eprintln!("loading model: {}", arguments.model);
        load_llama_model(address, &arguments.model).await?;
    }
    Ok(Some(server))
}

fn directory_component(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.') {
                character
            } else {
                '-'
            }
        })
        .collect()
}

fn timestamp() -> Result<String> {
    let now = unsafe { libc::time(std::ptr::null_mut()) };
    let mut local = std::mem::MaybeUninit::<libc::tm>::uninit();
    if unsafe { libc::localtime_r(&now, local.as_mut_ptr()) }.is_null() {
        return Err("cannot determine local time".into());
    }
    let local = unsafe { local.assume_init() };
    Ok(format!(
        "{:02}-{:02}-{:02}_{:02}-{:02}-{:02}",
        (local.tm_year + 1900) % 100,
        local.tm_mon + 1,
        local.tm_mday,
        local.tm_hour,
        local.tm_min,
        local.tm_sec
    ))
}

async fn run_benchmark(arguments: Arguments, report: &mut Option<Vec<u8>>) -> Result<()> {
    let root = find_repository_root()?;
    let tasks = root.join("benchmark/tasks").canonicalize()?;
    let name = Path::new(&arguments.benchmark);
    let mut components = name.components();
    if !matches!(components.next(), Some(std::path::Component::Normal(_)))
        || components.next().is_some()
    {
        return Err(format!("unknown benchmark: {}", arguments.benchmark).into());
    }
    let starter = tasks.join(name);
    if !starter.is_dir() || starter.canonicalize()?.parent() != Some(tasks.as_path()) {
        return Err(format!("unknown benchmark: {}", arguments.benchmark).into());
    }
    let prompt = fs::read_to_string(starter.join("prompt.md"))?;
    if arguments.provider == "strata" && arguments.model != "muse-glimmer-1.5" {
        return Err("strata serves only muse-glimmer-1.5".into());
    }
    let benchmark_root = match std::env::var_os("BENCHMARK_ROOT") {
        Some(root) => PathBuf::from(root),
        None => PathBuf::from(std::env::var_os("HOME").ok_or("HOME is not set")?)
            .join("agent-benchmarks"),
    };
    fs::create_dir_all(&benchmark_root)?;
    let name = format!(
        "{}-{}-{}",
        directory_component(&arguments.provider),
        directory_component(&arguments.model),
        timestamp()?
    );
    let run_directory = benchmark_root.join(name);
    fs::create_dir(&run_directory)?;
    let run_directory = run_directory.canonicalize()?;
    let workspace = run_directory.join("workspace");
    let log_path = run_directory.join("run.log");
    fs::create_dir(&workspace)?;
    eprintln!("workspace: {}", workspace.display());
    let log = fs::File::create(&log_path)?;
    eprintln!("log: {}", log_path.display());
    copy_starter(&starter, &workspace, true)?;
    initialize_workspace(&workspace).await?;

    let mut server = start_provider(&arguments, &root, &run_directory, &log).await?;

    let mut command = Command::new("shdn");
    if matches!(arguments.provider.as_str(), "llama" | "strata") {
        let model = &arguments.model;
        let provider = &arguments.provider;
        let address = if provider == "llama" {
            "http://127.0.0.1:8080"
        } else {
            "http://127.0.0.1:18080"
        };
        let state = run_directory.join("shodan");
        fs::create_dir(&state)?;
        let settings = serde_json::json!({
            "default_provider": provider,
            "providers": {provider: {
                "address": address,
                "default_model": model,
                "models": [{"name": model, "thinking_level": "high"}]
            }}
        });
        fs::write(state.join("settings.json"), serde_json::to_vec(&settings)?)?;
        command.arg("--state").arg(state);
    }
    command
        .current_dir(&workspace)
        .stdout(Stdio::piped())
        .stderr(Stdio::from(log))
        .args([
            "--provider",
            &arguments.provider,
            "--system-prompt",
            "blank",
            "--tools",
            "edit,bash,ls,read,grep,find,write,fetch",
            "--prompt",
            &prompt,
            "--benchmark",
            "--model",
            &arguments.model,
        ]);
    let mut shodan = Process::start(&mut command)?;
    let mut output = Vec::new();
    shodan
        .child
        .stdout
        .take()
        .expect("Shodan stdout is piped")
        .read_to_end(&mut output)
        .await?;
    let status = shodan.child.wait().await?;
    shodan.stop().await?;
    if let Some(server) = &mut server {
        server.stop().await?;
    }
    if status.success() || !output.is_empty() {
        *report = Some(output);
    }
    if !status.success() {
        return Err(format!("Shodan failed: {status}").into());
    }
    Ok(())
}

pub async fn run() {
    let arguments = Arguments::parse();
    let mut terminate =
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(signal) => signal,
            Err(error) => {
                eprintln!("benchmark: cannot handle termination: {error}");
                std::process::exit(1);
            }
        };
    let memory = MemoryMonitor::start();
    let mut report = None;
    let result = tokio::select! {
        result = run_benchmark(arguments, &mut report) => result,
        _ = tokio::signal::ctrl_c() => Err("interrupted".into()),
        _ = terminate.recv() => Err("terminated".into()),
    };
    memory.stop().await;
    let report_result = report.as_deref().map_or(Ok(()), print_report);
    if let Err(error) = result.and(report_result) {
        eprintln!("benchmark: {error}");
        std::process::exit(1);
    }
}
