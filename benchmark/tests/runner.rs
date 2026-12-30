use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

fn write_script(path: &Path, contents: &str) {
    fs::write(
        path,
        format!(
            "#!{}\n{contents}\n",
            std::env::var("TEST_SHELL").unwrap_or_else(|_| "/bin/sh".to_owned())
        ),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn create_fixture() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    let starter = root.path().join("benchmark/tasks/asteroids");
    fs::create_dir_all(starter.join("src")).unwrap();
    fs::create_dir_all(starter.join("target")).unwrap();
    fs::create_dir_all(starter.join("dist")).unwrap();
    fs::create_dir_all(root.path().join("bin")).unwrap();
    let git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|path| path.join("git"))
        .find(|path| path.is_file())
        .expect("git is required for benchmark tests");
    std::os::unix::fs::symlink(git, root.path().join("bin/git")).unwrap();
    fs::write(
        root.path().join(".gitconfig"),
        "[user]\nname = Test\nemail = test@localhost\n",
    )
    .unwrap();
    fs::write(root.path().join("flake.nix"), "{}").unwrap();
    fs::write(starter.join("prompt.md"), "Implement asteroids").unwrap();
    fs::write(starter.join("src/main.rs"), "starter").unwrap();
    root
}

fn create_command(root: &Path, provider: &str, benchmark: &str, model: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_benchmark"));
    command
        .current_dir(root)
        .args([provider, benchmark, "--model", model])
        .env("PATH", root.join("bin"))
        .env("TMPDIR", root)
        .env("HOME", root)
        .env("TEST_ROOT", root)
        .env_remove("BENCHMARK_ROOT");
    command
}

#[test]
fn run_cloud_benchmark_in_isolated_workspace() {
    let root = create_fixture();
    write_script(
        &root.path().join("bin/shdn"),
        r#"
pwd > "$TEST_ROOT/workspace"
printf '%s\n' "$@" > "$TEST_ROOT/args"
[ -f src/main.rs ] && [ ! -e target ] && [ ! -e dist ] || exit 3
printf changed > src/main.rs
printf 'diagnostic\n' >&2
printf '{"status":"completed","duration":306.9,"provider_duration":59.9,"output_tokens_per_second":35.8029,"final_message":"hello\\nworld"}\n'
"#,
    );
    let output = create_command(root.path(), "openrouter", "asteroids", "test-model")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("duration: 5m 6s\noutput_tokens_per_second: 35.8\nprovider_duration: 59s\nstatus: completed\nfinal_message: hello\nworld\n"));
    assert!(stdout.ends_with("final_message: hello\nworld\n"));
    assert!(stdout.contains("peak_ram_used: "));
    assert!(stdout.contains("peak_vram_used: "));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("diagnostic"));
    let log = stderr
        .lines()
        .find_map(|line| line.strip_prefix("log: "))
        .unwrap();
    assert_eq!(fs::read_to_string(log).unwrap(), "diagnostic\n");
    assert_eq!(
        fs::read_to_string(root.path().join("args")).unwrap(),
        "--provider\nopenrouter\n--system-prompt\nblank\n--tools\nedit,bash,ls,read,grep,find,write,fetch\n--prompt\nImplement asteroids\n--benchmark\n--model\ntest-model\n"
    );
    assert_eq!(
        fs::read_to_string(root.path().join("benchmark/tasks/asteroids/src/main.rs")).unwrap(),
        "starter"
    );
    let workspace = fs::read_to_string(root.path().join("workspace")).unwrap();
    let workspace = Path::new(workspace.trim());
    assert_eq!(workspace.file_name().unwrap(), "workspace");
    let run_directory = workspace.parent().unwrap();
    assert_eq!(
        run_directory.parent().unwrap(),
        root.path().join("agent-benchmarks")
    );
    let run_name = run_directory.file_name().unwrap().to_str().unwrap();
    let timestamp = run_name.strip_prefix("openrouter-test-model-").unwrap();
    assert_eq!(timestamp.len(), 17);
    for (index, byte) in timestamp.bytes().enumerate() {
        match index {
            2 | 5 | 11 | 14 => assert_eq!(byte, b'-'),
            8 => assert_eq!(byte, b'_'),
            _ => assert!(byte.is_ascii_digit()),
        }
    }
    assert_eq!(
        fs::read_to_string(workspace.join("src/main.rs")).unwrap(),
        "changed"
    );
    let git = root.path().join("bin/git");
    let baseline = Command::new(&git)
        .current_dir(workspace)
        .args(["show", "HEAD:src/main.rs"])
        .output()
        .unwrap();
    assert!(baseline.status.success());
    assert_eq!(baseline.stdout, b"starter");
    let diff = Command::new(&git)
        .current_dir(workspace)
        .args(["diff", "--", "src/main.rs"])
        .output()
        .unwrap();
    assert!(diff.status.success());
    let diff = String::from_utf8(diff.stdout).unwrap();
    assert!(diff.contains("-starter"));
    assert!(diff.contains("+changed"));
    fs::remove_dir_all(workspace.parent().unwrap()).unwrap();
}

#[test]
fn use_configured_benchmark_root_and_format_duration_boundary() {
    let root = create_fixture();
    let benchmark_root = root.path().join("custom/nested");
    write_script(
        &root.path().join("bin/shdn"),
        "printf '{\"duration\":60.9999999999,\"provider_duration\":61.5}\\n'",
    );
    let output = create_command(root.path(), "openrouter", "asteroids", "test-model")
        .env("BENCHMARK_ROOT", &benchmark_root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output
            .stdout
            .ends_with(b"duration: 60s\nprovider_duration: 1m 1s\n")
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    let workspace = stderr
        .lines()
        .find_map(|line| line.strip_prefix("workspace: "))
        .unwrap();
    assert!(Path::new(workspace).starts_with(benchmark_root));
}

#[test]
fn reject_invalid_report_durations() {
    let root = create_fixture();
    for duration in ["-0.5", "1e30"] {
        write_script(
            &root.path().join("bin/shdn"),
            &format!("printf '{{\"duration\":{duration}}}\\n'"),
        );
        let output = create_command(root.path(), "openrouter", "asteroids", duration)
            .output()
            .unwrap();
        assert!(!output.status.success(), "accepted duration {duration}");
    }
}

#[test]
fn run_any_task_from_tasks_directory() {
    let root = create_fixture();
    let task = root.path().join("benchmark/tasks/asteroids-plan");
    fs::create_dir(&task).unwrap();
    fs::write(task.join("prompt.md"), "Design asteroids").unwrap();
    fs::write(task.join("reference.bin"), [0, 1, 2]).unwrap();
    write_script(
        &root.path().join("bin/shdn"),
        r#"
printf '%s\n' "$@" > "$TEST_ROOT/args"
[ -f reference.bin ] && [ ! -e src/main.rs ] || exit 3
printf changed > reference.bin
printf '{"status":"completed"}\n'
"#,
    );
    let output = create_command(root.path(), "openrouter", "asteroids-plan", "test-model")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        fs::read_to_string(root.path().join("args"))
            .unwrap()
            .contains("--prompt\nDesign asteroids\n")
    );
    assert_eq!(fs::read(task.join("reference.bin")).unwrap(), [0, 1, 2]);
}

#[test]
fn pass_selected_model_to_shodan() {
    let root = create_fixture();
    write_script(
        &root.path().join("bin/shdn"),
        "printf '%s\\n' \"$@\" > \"$TEST_ROOT/args\"; printf '{\"status\":\"completed\"}\\n'",
    );
    let output = create_command(root.path(), "openrouter", "asteroids", "example-model")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(
        fs::read_to_string(root.path().join("args"))
            .unwrap()
            .contains("--model\nexample-model\n")
    );
}

#[test]
fn reject_task_paths_outside_tasks_directory() {
    let root = create_fixture();
    std::os::unix::fs::symlink(root.path(), root.path().join("benchmark/tasks/outside")).unwrap();
    for name in ["../asteroids", "/tmp", "outside"] {
        let output = create_command(root.path(), "llama", name, "test-model")
            .output()
            .unwrap();
        assert!(!output.status.success(), "accepted {name}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("unknown benchmark"));
    }
}

#[test]
fn show_results_when_shodan_fails() {
    let root = create_fixture();
    write_script(
        &root.path().join("bin/shdn"),
        "printf '{\"status\":\"failed\"}\\n'; exit 2",
    );
    let output = create_command(root.path(), "openrouter", "asteroids", "test-model")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("status: failed\n"));
    assert!(stdout.contains("peak_ram_used: "));
    assert!(stdout.contains("peak_vram_used: "));
    let stderr = String::from_utf8_lossy(&output.stderr);
    let workspace = stderr
        .lines()
        .find_map(|line| line.strip_prefix("workspace: "))
        .unwrap();
    let log = stderr
        .lines()
        .find_map(|line| line.strip_prefix("log: "))
        .unwrap();
    assert!(Path::new(workspace).is_dir());
    assert!(Path::new(log).is_file());
}

#[test]
fn require_model() {
    let root = create_fixture();
    let output = Command::new(env!("CARGO_BIN_EXE_benchmark"))
        .current_dir(root.path())
        .args(["llama", "asteroids"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--model"));
}

#[test]
fn reject_unknown_benchmark_before_starting_provider() {
    let root = create_fixture();
    let output = create_command(root.path(), "llama", "unknown", "test-model")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown benchmark"));
}

#[test]
fn serve_fake_provider() {
    if std::env::var_os("BENCHMARK_FAKE_SERVER").is_none() {
        return;
    }
    let address =
        std::env::var("BENCHMARK_FAKE_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8080".to_owned());
    let listener = TcpListener::bind(address).unwrap();
    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        let mut request = [0; 1024];
        let size = stream.read(&mut request).unwrap();
        if request.starts_with(b"GET /props?") {
            fs::write(
                Path::new(&std::env::var("TEST_ROOT").unwrap()).join("model-request"),
                &request[..size],
            )
            .unwrap();
        }
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
    }
}

#[test]
fn manage_local_provider_lifecycle() {
    let root = create_fixture();
    let test_binary = std::env::current_exe().unwrap();
    write_script(
        &root.path().join("bin/rocm-server"),
        &format!(
            "BENCHMARK_FAKE_SERVER=1 exec '{}' --exact serve_fake_provider --nocapture",
            test_binary.display()
        ),
    );
    write_script(
        &root.path().join("bin/shdn"),
        "[ -f \"$TEST_ROOT/model-request\" ] || exit 4; printf '{\"status\":\"completed\"}\\n'",
    );
    let output = create_command(root.path(), "llama", "asteroids", "test-model")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.ends_with(b"status: completed\n"));
    assert!(
        fs::read_to_string(root.path().join("model-request"))
            .unwrap()
            .contains("model=%74%65%73%74%2D%6D%6F%64%65%6C&autoload=true")
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    let workspace = stderr
        .lines()
        .find_map(|line| line.strip_prefix("workspace: "))
        .unwrap();
    let settings: serde_json::Value = serde_json::from_slice(
        &fs::read(
            Path::new(workspace)
                .parent()
                .unwrap()
                .join("shodan/settings.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(settings["default_provider"], "llama");
    assert_eq!(
        settings["providers"]["llama"]["address"],
        "http://127.0.0.1:8080"
    );
    assert_eq!(
        settings["providers"]["llama"]["models"][0]["name"],
        "test-model"
    );
    assert_eq!(
        settings["providers"]["llama"]["models"][0]["thinking_level"],
        "high"
    );
    let log = stderr
        .lines()
        .find_map(|line| line.strip_prefix("log: "))
        .unwrap();
    assert!(fs::read_to_string(log).unwrap().contains("running 1 test"));
    assert!(!stderr.contains("running 1 test"));
    assert!(TcpListener::bind("127.0.0.1:8080").is_ok());

    let output = create_command(root.path(), "llama", "asteroids", "other/model")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(
        fs::read_to_string(root.path().join("model-request"))
            .unwrap()
            .contains("model=%6F%74%68%65%72%2F%6D%6F%64%65%6C&autoload=true")
    );

    write_script(&root.path().join("bin/shdn"), "exit 2");
    let output = create_command(root.path(), "llama", "asteroids", "failure-model")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(TcpListener::bind("127.0.0.1:8080").is_ok());

    let occupied = TcpListener::bind("127.0.0.1:8080").unwrap();
    let output = create_command(root.path(), "llama", "asteroids", "occupied-model")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unavailable"));
    let workspace = stderr
        .lines()
        .find_map(|line| line.strip_prefix("workspace: "))
        .unwrap();
    let log = stderr
        .lines()
        .find_map(|line| line.strip_prefix("log: "))
        .unwrap();
    assert!(Path::new(workspace).is_dir());
    assert!(Path::new(log).is_file());
    drop(occupied);

    interrupt_run_and_check_workspace(root.path(), "llama");
    assert!(TcpListener::bind("127.0.0.1:8080").is_ok());
}

#[test]
fn run_strata_with_isolated_shodan_configuration() {
    let root = create_fixture();
    let test_binary = std::env::current_exe().unwrap();
    write_script(
        &root.path().join("bin/strata-server"),
        &format!(
            "BENCHMARK_FAKE_SERVER=1 BENCHMARK_FAKE_ADDRESS=127.0.0.1:18080 exec '{}' --exact serve_fake_provider --nocapture",
            test_binary.display()
        ),
    );
    write_script(
        &root.path().join("bin/shdn"),
        "printf '%s\\n' \"$@\" > \"$TEST_ROOT/args\"; printf '{\"status\":\"completed\"}\\n'",
    );
    let output = create_command(root.path(), "strata", "asteroids", "muse-glimmer-1.5")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let args = fs::read_to_string(root.path().join("args")).unwrap();
    let mut args = args.lines();
    assert_eq!(args.next(), Some("--state"));
    let state = Path::new(args.next().unwrap());
    let settings: serde_json::Value =
        serde_json::from_slice(&fs::read(state.join("settings.json")).unwrap()).unwrap();
    assert_eq!(settings["default_provider"], "strata");
    assert_eq!(
        settings["providers"]["strata"]["address"],
        "http://127.0.0.1:18080"
    );
    assert_eq!(
        settings["providers"]["strata"]["default_model"],
        "muse-glimmer-1.5"
    );
    assert_eq!(
        settings["providers"]["strata"]["models"][0]["thinking_level"],
        "high"
    );
    assert!(settings["providers"].get("llama").is_none());
    assert_eq!(args.next(), Some("--provider"));
    assert_eq!(args.next(), Some("strata"));
    assert!(TcpListener::bind("127.0.0.1:18080").is_ok());
}

#[test]
fn preserve_workspace_when_cloud_run_is_interrupted() {
    let root = create_fixture();
    interrupt_run_and_check_workspace(root.path(), "openrouter");
}

fn interrupt_run_and_check_workspace(root: &Path, provider: &str) {
    write_script(
        &root.join("bin/shdn"),
        "pwd > \"$TEST_ROOT/workspace\"; while :; do :; done",
    );
    let child = create_command(root, provider, "asteroids", "interrupted-model")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !root.join("workspace").exists() {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(10));
    }
    let workspace = fs::read_to_string(root.join("workspace")).unwrap();
    unsafe { libc::kill(i32::try_from(child.id()).unwrap(), libc::SIGINT) };
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("peak_ram_used: "));
    assert!(stdout.contains("peak_vram_used: "));
    assert!(Path::new(workspace.trim()).exists());
    fs::remove_dir_all(Path::new(workspace.trim()).parent().unwrap()).unwrap();
}
