use std::process::Command;

use crate::config::resolved::ResolvedPrefix;
use crate::runtime::Runtime;

pub fn build_run_command(runtime: &Runtime, prefix: &ResolvedPrefix, args: &[String]) -> Command {
    let mut cmd = Command::new(&runtime.wine);
    cmd.envs(&runtime.env);

    if args.is_empty() {
        if let Some(exe) = prefix.exe.as_ref() {
            cmd.arg(exe);
        }
    } else {
        cmd.args(args);
    }

    cmd
}
