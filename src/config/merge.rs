use std::collections::HashMap;
use std::path::{Path, PathBuf};

use tracing::warn;

use super::load::ConfigLayer;
use super::raw::{PrefixConfig, RawConfig, VariantConfig, WineConfig};

pub fn merge_all(layers: Vec<ConfigLayer>) -> RawConfig {
    let mut result = RawConfig::default();

    // Track sources for top-level entries
    let mut wine_sources: HashMap<String, PathBuf> = HashMap::new();
    let mut prefix_sources: HashMap<String, PathBuf> = HashMap::new();

    for layer in layers {
        merge_raw(&mut result, layer, &mut wine_sources, &mut prefix_sources);
    }

    result
}

fn merge_raw(
    base: &mut RawConfig,
    layer: ConfigLayer,
    wine_sources: &mut HashMap<String, PathBuf>,
    prefix_sources: &mut HashMap<String, PathBuf>,
) {
    for (name, wine) in layer.config.wines {
        match base.wines.get_mut(&name) {
            Some(existing) => {
                let prev = wine_sources.get(&name).cloned();
                merge_wine(&name, existing, wine, prev.as_deref(), &layer.source);
                wine_sources.insert(name, layer.source.clone());
            }
            None => {
                base.wines.insert(name.clone(), wine);
                wine_sources.insert(name, layer.source.clone());
            }
        }
    }

    for (name, prefix) in layer.config.prefixes {
        match base.prefixes.get_mut(&name) {
            Some(existing) => {
                let prev = prefix_sources.get(&name).cloned();
                merge_prefix(&name, existing, prefix, prev.as_deref(), &layer.source);
                prefix_sources.insert(name, layer.source.clone());
            }
            None => {
                base.prefixes.insert(name.clone(), prefix);
                prefix_sources.insert(name, layer.source.clone());
            }
        }
    }
}

fn merge_wine(
    name: &str,
    base: &mut WineConfig,
    next: WineConfig,
    prev_src: Option<&Path>,
    curr_src: &Path,
) {
    let owner = format!("wine '{name}'");

    // wine path is not Option, handle separately
    if base.wine != next.wine {
        if let Some(prev) = prev_src {
            warn!(
                "{owner}: field 'wine' overridden ({} -> {})",
                prev.display(),
                curr_src.display()
            );
        }
        base.wine = next.wine;
    }

    merge_scalar(
        &owner,
        "winetricks",
        &mut base.winetricks,
        next.winetricks,
        prev_src,
        curr_src,
    );
    merge_scalar(
        &owner,
        "version",
        &mut base.version,
        next.version,
        prev_src,
        curr_src,
    );
}

fn merge_prefix(
    name: &str,
    base: &mut PrefixConfig,
    next: PrefixConfig,
    prev_src: Option<&Path>,
    curr_src: &Path,
) {
    let owner = format!("prefix '{name}'");

    merge_scalar(
        &owner,
        "wine",
        &mut base.wine,
        next.wine,
        prev_src,
        curr_src,
    );
    merge_scalar(
        &owner,
        "arch",
        &mut base.arch,
        next.arch,
        prev_src,
        curr_src,
    );
    merge_scalar(&owner, "exe", &mut base.exe, next.exe, prev_src, curr_src);
    if !next.args.is_empty() {
        if !base.args.is_empty() {
            if let Some(prev) = prev_src {
                warn!(
                    "{owner}: field 'args' extended ({} -> {})",
                    prev.display(),
                    curr_src.display()
                );
            }
        }
        base.args.extend(next.args);
    }
    merge_scalar(
        &owner,
        "path",
        &mut base.path,
        next.path,
        prev_src,
        curr_src,
    );

    merge_variants(
        &owner,
        &mut base.variants,
        next.variants,
        prev_src,
        curr_src,
    );

    for (k, v) in next.env {
        if base.env.contains_key(&k) {
            if let Some(prev) = prev_src {
                warn!(
                    "prefix '{name}': env '{k}' overridden ({} -> {})",
                    prev.display(),
                    curr_src.display()
                );
            }
        }
        base.env.insert(k, v);
    }
}

fn merge_variants(
    owner: &str,
    base: &mut Vec<VariantConfig>,
    next: Vec<VariantConfig>,
    prev_src: Option<&Path>,
    curr_src: &Path,
) {
    for variant in next {
        if let Some(existing) = base.iter_mut().find(|item| item.name == variant.name) {
            if let Some(prev) = prev_src {
                warn!(
                    "{owner}: variant '{}' overridden ({} -> {})",
                    variant.name,
                    prev.display(),
                    curr_src.display()
                );
            }
            *existing = variant;
        } else {
            base.push(variant);
        }
    }
}

fn merge_scalar<T: std::fmt::Debug>(
    owner: &str,
    field: &str,
    base: &mut Option<T>,
    next: Option<T>,
    prev_src: Option<&Path>,
    curr_src: &Path,
) {
    if let Some(next_val) = next {
        if base.is_some() {
            if let Some(prev) = prev_src {
                warn!(
                    "{owner}: field '{field}' overridden ({} -> {})",
                    prev.display(),
                    curr_src.display()
                );
            }
        }
        *base = Some(next_val);
    }
}
