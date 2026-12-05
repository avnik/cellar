use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;

use super::{
    overrides::CliOverrides,
    raw::{PrefixConfig, RawConfig, WineConfig},
    resolved::{
        PrefixArch, ResolvedConfig, ResolvedPrefix, ResolvedVariant, ResolvedWine, ResolvedWineRef,
    },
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

    let root = prefix
        .path
        .ok_or_else(|| anyhow!("prefix path is not specified"))?;

    let layout = detect_layout(&root).with_context(|| "failed to detect prefix layout")?;

    let arch = match prefix.arch {
        Some(s) => Some(s.parse().with_context(|| format!("invalid arch `{}`", s))?),
        None if matches!(layout, PrefixLayout::Legacy { .. }) => None,
        None => Some(PrefixArch::default()),
    };

    if matches!(layout, PrefixLayout::New { .. }) {
        anyhow::bail!("prefix does not exist yet (use `cellar new`)");
    }

    Ok(ResolvedPrefix {
        name,
        layout,
        wine: wine_ref,
        arch,
        exe: prefix.exe,
        args: prefix.args,
        variants: prefix
            .variants
            .into_iter()
            .map(|variant| {
                (
                    variant.name,
                    ResolvedVariant {
                        exe: variant.exe,
                        args: variant.args,
                        env: variant.env,
                    },
                )
            })
            .collect(),
        env: prefix.env,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time works")
            .as_nanos();

        let dir =
            std::env::temp_dir().join(format!("cellar-{name}-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn write_file(path: &PathBuf) {
        fs::write(path, b"").expect("write file");
    }

    fn make_legacy_prefix() -> PathBuf {
        let root = unique_temp_dir("legacy");
        fs::create_dir_all(root.join("drive_c")).expect("drive_c");
        fs::create_dir_all(root.join("dosdevices")).expect("dosdevices");
        write_file(&root.join("system.reg"));
        write_file(&root.join("dosdevices/c:"));
        root
    }

    fn make_modern_prefix() -> PathBuf {
        let root = unique_temp_dir("modern");
        let game = root.join("game");
        fs::create_dir_all(game.join("drive_c")).expect("drive_c");
        fs::create_dir_all(game.join("dosdevices")).expect("dosdevices");
        write_file(&game.join("system.reg"));
        write_file(&game.join("dosdevices/c:"));
        root
    }

    #[test]
    fn resolves_wow64_arch_from_config() {
        let cfg = validate_and_resolve(
            RawConfig {
                wines: HashMap::from([(
                    "stable".to_string(),
                    WineConfig {
                        wine: PathBuf::from("/nix/store/wine/bin/wine"),
                        winetricks: None,
                        version: Some("10.0".to_string()),
                    },
                )]),
                prefixes: HashMap::from([(
                    "skyrim".to_string(),
                    PrefixConfig {
                        wine: Some("stable".to_string()),
                        arch: Some("wow64".to_string()),
                        exe: None,
                        path: Some(make_modern_prefix()),
                        args: Vec::new(),
                        env: HashMap::new(),
                        variants: Vec::new(),
                    },
                )]),
            },
            CliOverrides {},
        )
        .expect("config should validate");

        assert_eq!(cfg.prefixes["skyrim"].arch, Some(PrefixArch::Wow64));
    }

    #[test]
    fn legacy_prefix_keeps_unknown_arch() {
        let mut out = validate_and_resolve(
            RawConfig {
                wines: HashMap::from([(
                    "stable".to_string(),
                    WineConfig {
                        wine: PathBuf::from("/nix/store/wine/bin/wine"),
                        winetricks: None,
                        version: Some("10.0".to_string()),
                    },
                )]),
                prefixes: HashMap::from([(
                    "oldgame".to_string(),
                    PrefixConfig {
                        wine: Some("stable".to_string()),
                        arch: None,
                        exe: None,
                        path: Some(make_legacy_prefix()),
                        args: Vec::new(),
                        env: HashMap::new(),
                        variants: Vec::new(),
                    },
                )]),
            },
            CliOverrides {},
        )
        .expect("config should validate");

        let legacy = out.prefixes.remove("oldgame").expect("prefix exists");
        assert_eq!(legacy.arch, None);
    }

    #[test]
    fn modern_prefix_defaults_to_win64_arch() {
        let out = validate_and_resolve(
            RawConfig {
                wines: HashMap::from([(
                    "stable".to_string(),
                    WineConfig {
                        wine: PathBuf::from("/nix/store/wine/bin/wine"),
                        winetricks: None,
                        version: Some("10.0".to_string()),
                    },
                )]),
                prefixes: HashMap::from([(
                    "skyrim".to_string(),
                    PrefixConfig {
                        wine: Some("stable".to_string()),
                        arch: None,
                        exe: None,
                        path: Some(make_modern_prefix()),
                        args: Vec::new(),
                        env: HashMap::new(),
                        variants: Vec::new(),
                    },
                )]),
            },
            CliOverrides {},
        )
        .expect("config should validate");

        let prefix = out.prefixes.get("skyrim").expect("prefix exists");
        assert_eq!(prefix.arch, Some(PrefixArch::Win64));
    }
}
