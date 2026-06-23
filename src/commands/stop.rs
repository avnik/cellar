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
