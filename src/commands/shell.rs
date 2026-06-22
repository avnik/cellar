use std::path::PathBuf;
use std::process::Command;

use crate::runtime::Runtime;

pub fn build_shell_command(runtime: &Runtime, shell: Option<PathBuf>) -> Command {
    let program = shell.unwrap_or_else(|| PathBuf::from("/bin/sh"));
    let mut cmd = Command::new(program);
    cmd.envs(&runtime.env);
    cmd
}
