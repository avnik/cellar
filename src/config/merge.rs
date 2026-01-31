use std::collections::HashMap;

use super::raw::{PrefixConfig, RawConfig, WineConfig};

pub fn merge_all(configs: Vec<RawConfig>) -> RawConfig {
    let mut result = RawConfig::default();

    for cfg in configs {
        merge_raw(&mut result, cfg);
    }

    result
}

fn merge_raw(base: &mut RawConfig, next: RawConfig) {
    merge_map(&mut base.wines, next.wines, merge_wine);
    merge_map(&mut base.prefixes, next.prefixes, merge_prefix);
}

fn merge_map<K, V>(
    base: &mut HashMap<K, V>,
    next: HashMap<K, V>,
    merge_value: fn(&mut V, V),
)
where
    K: std::cmp::Eq + std::hash::Hash,
{
    for (key, value) in next {
        match base.get_mut(&key) {
            Some(existing) => merge_value(existing, value),
            None => {
                base.insert(key, value);
            }
        }
    }
}

fn merge_wine(base: &mut WineConfig, next: WineConfig) {
    // wine path is mandatory → last one wins
    base.wine = next.wine;

    if next.winetricks.is_some() {
        base.winetricks = next.winetricks;
    }

    if next.version.is_some() {
        base.version = next.version;
    }
}

fn merge_prefix(base: &mut PrefixConfig, next: PrefixConfig) {
    if next.wine.is_some() {
        base.wine = next.wine;
    }

    if next.arch.is_some() {
        base.arch = next.arch;
    }

    if next.exe.is_some() {
        base.exe = next.exe;
    }

    // env vars are merged key-by-key
    for (k, v) in next.env {
        base.env.insert(k, v);
    }
}

