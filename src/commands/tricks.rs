use std::process::Command;

use anyhow::{anyhow, Result};

use crate::config::resolved::ResolvedPrefix;
use crate::runtime::Runtime;

pub fn build_tricks_command(
    runtime: &Runtime,
    prefix: &ResolvedPrefix,
    verbs: &[String],
) -> Result<Command> {
    let winetricks = prefix
        .wine
        .config
        .winetricks
        .as_ref()
        .ok_or_else(|| anyhow!("selected wine does not provide winetricks"))?;

    let mut cmd = Command::new(winetricks);
    cmd.envs(&runtime.env);
    cmd.args(verbs);
    Ok(cmd)
}
