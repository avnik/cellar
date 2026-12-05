use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};

use crate::process::find_processes_with_env_content;

pub fn build_ps_command(prefix_path: &Path, args: &[String]) -> Result<Command> {
    let prefix_path = prefix_path.to_string_lossy();
    let pids = find_processes_with_env_content(&prefix_path)?;
    let mut command = Command::new("ps");
    command.args(args);
    command.arg("-o");
    command.arg("pid,ppid,stat,etime,cmd");
    command.arg("-p");
    command.arg(
        pids.iter()
            .map(i32::to_string)
            .collect::<Vec<_>>()
            .join(","),
    );

    Ok(command)
}

pub fn run_ps(prefix_path: &Path, args: &[String]) -> Result<std::process::ExitStatus> {
    build_ps_command(prefix_path, args)?
        .status()
        .context("failed to run system ps")
}
