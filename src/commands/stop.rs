use std::process::Command;

use crate::config::resolved::ResolvedPrefix;
use crate::runtime::Runtime;

pub fn build_stop_command(runtime: &Runtime, _prefix: &ResolvedPrefix) -> Command {
    let mut cmd = Command::new(&runtime.wine);
    cmd.envs(&runtime.env);
    cmd.arg("wineboot.exe");
    cmd.arg("-k");
    cmd
}

pub fn build_wineserver_stop_command(runtime: &Runtime) -> Command {
    let wineserver = runtime
        .wine
        .parent()
        .unwrap_or(runtime.wine.as_path())
        .join("wineserver");
    let mut command = Command::new(wineserver);
    command.envs(&runtime.env);
    command.arg("-k");
    command
}
