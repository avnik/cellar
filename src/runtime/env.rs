use std::collections::HashMap;
use std::path::Path;

use crate::config::resolved::ResolvedPrefix;

pub fn build_env(prefix: &ResolvedPrefix, wineprefix: &Path) -> HashMap<String, String> {
    let mut env = prefix.env.clone();
    env.insert("WINEPREFIX".to_string(), wineprefix.display().to_string());
    env
}
