use clap::Parser;
use std::error::Error;
use std::fs;
use std::io;
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio::time::{Instant, sleep, timeout};

#[derive(Parser)]
struct Arguments {
    provider: String,
    benchmark: String,
    #[arg(long)]
    model: Option<String>,
}

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Process {
    child: Child,
    group: Option<i32>,
}

impl Process {
    fn start(command: &mut Command) -> io::Result<Self> {
        command.process_group(0).kill_on_drop(true);
        let child = command.spawn()?;
        let group = i32::try_from(
            child
                .id()
                .ok_or_else(|| io::Error::other("child has no process ID"))?,
        )
        .map_err(|error| io::Error::other(format!("invalid process ID: {error}")))?;
        Ok(Self {
            child,
            group: Some(group),
        })
    }

    async fn stop(&mut self) -> io::Result<()> {
        let Some(group) = self.group.take() else {
            return Ok(());
        };
        let result = unsafe { libc::kill(-group, libc::SIGKILL) };
        if result != 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(libc::ESRCH) {
                return Err(error);
            }
        }
        self.child.wait().await?;
        Ok(())
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if let Some(group) = self.group {
            unsafe { libc::kill(-group, libc::SIGKILL) };
        }
    }
}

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

async fn check_server_ready(address: SocketAddr) -> bool {
    let check = async {
        let mut stream = TcpStream::connect(address).await?;
        stream
            .write_all(b"GET /v1/models HTTP/1.0\r\nHost: localhost\r\n\r\n")
            .await?;
        let mut response = [0; 12];
        stream.read_exact(&mut response).await?;
        Ok::<_, io::Error>(response == *b"HTTP/1.1 200" || response == *b"HTTP/1.0 200")
    };
    matches!(timeout(Duration::from_secs(2), check).await, Ok(Ok(true)))
}

async fn wait_for_server(server: &mut Process, address: SocketAddr) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(status) = server.child.try_wait()? {
            return Err(format!("provider exited before becoming ready: {status}").into());
        }
        if check_server_ready(address).await {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(
                format!("provider at {address} did not become ready within 60 seconds").into(),
            );
        }
        sleep(Duration::from_millis(250)).await;
    }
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
            serde_json::Value::Number(rate) if name == "output_tokens_per_second" => {
                if let Some(rate) = rate.as_f64() {
                    println!("{name}: {rate:.1}");
                } else {
                    println!("{name}: {rate}");
                }
            }
            _ => println!("{name}: {value}"),
        }
    }
    Ok(())
}

async fn run_benchmark(arguments: Arguments) -> Result<()> {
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
    let run_directory = tempfile::tempdir()?.keep().canonicalize()?;
    let workspace = run_directory.join("workspace");
    let log_path = run_directory.join("run.log");
    fs::create_dir(&workspace)?;
    eprintln!("workspace: {}", workspace.display());
    let log = fs::File::create(&log_path)?;
    eprintln!("log: {}", log_path.display());
    copy_starter(&starter, &workspace, true)?;

    let local = match arguments.provider.as_str() {
        "llama" => Some(("rocm-server", "127.0.0.1:8080")),
        "radiance" => Some(("radiance-server", "127.0.0.1:8000")),
        _ => None,
    };
    let mut server = if let Some((command, address)) = local {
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
            .current_dir(&root)
            .stdout(Stdio::from(log.try_clone()?))
            .stderr(Stdio::from(log.try_clone()?));
        let mut server = Process::start(&mut command)?;
        wait_for_server(&mut server, address).await?;
        Some(server)
    } else {
        None
    };

    let mut command = Command::new("shdn");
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
            "bash,read,ls,write,edit",
            "--prompt",
            &prompt,
            "--benchmark",
        ]);
    if let Some(model) = &arguments.model {
        command.args(["--model", model]);
    }
    let mut shodan = Process::start(&mut command)?;
    let mut output = Vec::new();
    shodan
        .child
        .stdout
        .take()
        .ok_or("Shodan stdout unavailable")?
        .read_to_end(&mut output)
        .await?;
    let status = shodan.child.wait().await?;
    shodan.stop().await?;
    if let Some(server) = &mut server {
        server.stop().await?;
    }
    if !output.is_empty() {
        print_report(&output)?;
    } else if status.success() {
        return Err("Shodan returned no benchmark result".into());
    }
    if !status.success() {
        return Err(format!("Shodan failed: {status}").into());
    }
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let arguments = Arguments::parse();
    let mut terminate =
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(signal) => signal,
            Err(error) => {
                eprintln!("benchmark: cannot handle termination: {error}");
                std::process::exit(1);
            }
        };
    let result = tokio::select! {
        result = run_benchmark(arguments) => result,
        _ = tokio::signal::ctrl_c() => Err("interrupted".into()),
        _ = terminate.recv() => Err("terminated".into()),
    };
    if let Err(error) = result {
        eprintln!("benchmark: {error}");
        std::process::exit(1);
    }
}
