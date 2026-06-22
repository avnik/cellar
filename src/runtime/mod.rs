use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;

use crate::config::resolved::ResolvedPrefix;

pub mod env;

#[derive(Debug, Clone)]
pub struct Runtime {
    pub wine: PathBuf,
    pub wineprefix: PathBuf,
    pub env: HashMap<String, String>,
}

pub fn prepare_runtime(prefix: &ResolvedPrefix) -> Result<Runtime> {
    let wineprefix = prefix.layout.wineprefix().to_path_buf();
    let env = env::build_env(prefix, &wineprefix);

    Ok(Runtime {
        wine: prefix.wine.config.wine.clone(),
        wineprefix,
        env,
    })
}
