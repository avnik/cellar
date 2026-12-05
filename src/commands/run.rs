use std::process::Command;

use anyhow::{anyhow, Result};

use crate::config::resolved::ResolvedPrefix;
use crate::runtime::Runtime;
use crate::state::{needs_upgrade, State};

pub fn build_run_command(
    runtime: &Runtime,
    prefix: &ResolvedPrefix,
    variant_name: Option<&str>,
    args: &[String],
) -> Result<Command> {
    let variant = match variant_name {
        Some(name) => Some(prefix.variants.get(name).ok_or_else(|| {
            anyhow!(
                "unknown variant '{}' for prefix '{}'; configured variants: {}",
                name,
                prefix.name,
                prefix
                    .variants
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?),
        None => None,
    };
    let exe = variant
        .and_then(|variant| variant.exe.as_ref())
        .or(prefix.exe.as_ref());

    let mut cmd = Command::new(&runtime.wine);
    cmd.envs(&runtime.env);
    cmd.envs(&prefix.env);
    if let Some(variant) = variant {
        cmd.envs(&variant.env);
    }
    if let Some(exe) = exe {
        cmd.arg(exe);
    }
    if let Some(variant) = variant {
        cmd.args(&variant.args);
    } else {
        cmd.args(&prefix.args);
    }
    cmd.args(args);

    Ok(cmd)
}

pub fn build_upgrade_command(
    runtime: &Runtime,
    state: &State,
    current_version: Option<&str>,
) -> Command {
    let mut cmd = Command::new(&runtime.wine);
    cmd.envs(&runtime.env);

    if needs_upgrade(current_version, state) {
        cmd.arg("wineboot.exe");
        cmd.arg("/u");
    }

    cmd
}
