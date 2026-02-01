use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;

use super::{
    overrides::CliOverrides,
    raw::{PrefixConfig, RawConfig, WineConfig},
    resolved::{PrefixArch, ResolvedConfig, ResolvedPrefix, ResolvedWine, ResolvedWineRef},
};
use crate::prefix::layout::{detect_layout, PrefixLayout};

/// Validate and resolve merged configuration into a fully usable form.
///
/// This function enforces all invariants required for runtime execution.
pub fn validate_and_resolve(raw: RawConfig, overrides: CliOverrides) -> Result<ResolvedConfig> {
    let wines = resolve_wines(raw.wines)?;
    let prefixes = resolve_prefixes(raw.prefixes, &wines, &overrides)?;

    Ok(ResolvedConfig { wines, prefixes })
}

fn resolve_wines(wines: HashMap<String, WineConfig>) -> Result<HashMap<String, ResolvedWine>> {
    if wines.is_empty() {
        bail!("no wine implementations defined");
    }

    let mut out = HashMap::with_capacity(wines.len());

    for (name, wine) in wines {
        out.insert(
            name,
            ResolvedWine {
                wine: wine.wine,
                winetricks: wine.winetricks,
                version: wine.version,
            },
        );
    }

    Ok(out)
}

fn resolve_prefixes(
    prefixes: HashMap<String, PrefixConfig>,
    wines: &HashMap<String, ResolvedWine>,
    overrides: &CliOverrides,
) -> Result<HashMap<String, ResolvedPrefix>> {
    let mut out = HashMap::with_capacity(prefixes.len());

    for (name, prefix) in prefixes {
        let resolved = resolve_prefix(name.clone(), prefix, wines, overrides)
            .with_context(|| format!("while resolving prefix `{}`", &name))?;

        out.insert(name, resolved);
    }

    Ok(out)
}

fn resolve_prefix(
    name: String,
    prefix: PrefixConfig,
    wines: &HashMap<String, ResolvedWine>,
    _overrides: &CliOverrides,
) -> Result<ResolvedPrefix> {
    let wine_name = prefix
        .wine
        .ok_or_else(|| anyhow!("prefix does not specify wine"))?;

    let wine = wines
        .get(&wine_name)
        .ok_or_else(|| anyhow!("unknown wine `{}`", wine_name))?;

    let wine_ref = ResolvedWineRef {
        name: wine_name,
        config: wine.clone(), // small, acceptable; can be Arc later
    };

    let arch = match prefix.arch {
        Some(s) => s.parse().with_context(|| format!("invalid arch `{}`", s))?,
        None => PrefixArch::default(),
    };

    let root = prefix
        .path
        .ok_or_else(|| anyhow!("prefix path is not specified"))?;

    let layout = detect_layout(&root).with_context(|| "failed to detect prefix layout")?;

    if matches!(layout, PrefixLayout::New { .. }) {
        anyhow::bail!("prefix does not exist yet (use `cellar new`)");
    }

    Ok(ResolvedPrefix {
        name,
        layout,
        wine: wine_ref,
        arch,
        exe: prefix.exe,
        env: prefix.env,
    })
}
