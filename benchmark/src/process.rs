use std::io;
use tokio::process::{Child, Command};

pub struct Process {
    pub child: Child,
    group: Option<i32>,
}

impl Process {
    pub fn start(command: &mut Command) -> io::Result<Self> {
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

    pub async fn stop(&mut self) -> io::Result<()> {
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
