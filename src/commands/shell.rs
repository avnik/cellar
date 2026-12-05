use std::path::PathBuf;
use std::process::{Command, ExitStatus};

use anyhow::{Context, Result};

use crate::runtime::Runtime;

pub fn build_shell_command(
    runtime: &Runtime,
    shell: Option<PathBuf>,
    prefix_name: &str,
    winetricks: Option<PathBuf>,
) -> Command {
    let program = shell.unwrap_or_else(|| PathBuf::from("/bin/sh"));
    let mut cmd = Command::new(program);
    cmd.envs(&runtime.env);
    let mut paths = vec![runtime
        .wine
        .parent()
        .unwrap_or(runtime.wine.as_path())
        .to_path_buf()];
    if let Some(winetricks) = winetricks {
        if let Some(path) = winetricks.parent() {
            paths.push(path.to_path_buf());
        }
    }
    if let Some(existing_path) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&existing_path));
    }
    if let Ok(path) = std::env::join_paths(paths) {
        cmd.env("PATH", path);
    }
    cmd.env("PS1", format!("[cellar:{prefix_name}] $PS1"));
    cmd
}

pub fn run_shell_command(
    runtime: &Runtime,
    shell: Option<PathBuf>,
    prefix_name: &str,
    winetricks: Option<PathBuf>,
) -> Result<ExitStatus> {
    build_shell_command(runtime, shell, prefix_name, winetricks)
        .status()
        .context("failed to run shell")
}
