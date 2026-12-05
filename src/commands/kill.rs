use std::path::Path;

use anyhow::{Context, Result};
use nix::sys::signal::{kill, Signal};
use nix::unistd::Pid;

use crate::process::find_processes_with_env_content;

pub fn kill_prefix_processes(prefix_path: &Path, force: bool) -> Result<Vec<i32>> {
    let prefix_path = prefix_path.to_string_lossy();
    let pids = find_processes_with_env_content(&prefix_path)?;
    let signal = if force {
        Signal::SIGKILL
    } else {
        Signal::SIGTERM
    };

    for pid in &pids {
        kill(Pid::from_raw(*pid), signal)
            .with_context(|| format!("failed to send {signal} to process {pid}"))?;
    }

    Ok(pids)
}
