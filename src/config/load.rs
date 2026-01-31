use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::RawConfig;

#[derive(Debug)]
pub struct ConfigLayer {
    pub source: PathBuf,
    pub config: RawConfig,
}

pub fn load_configs(prefix_root: Option<&Path>) -> Result<Vec<ConfigLayer>> {
    let mut configs = Vec::new();

    if let Ok(path) = env::var("CELLAR_CONFIG") {
        let path = PathBuf::from(path);
        let cfg = load_file(path)?;
        configs.push(cfg);
    }

    let user_dir = dirs::home_dir().map(|p| p.join(".local/cellar"));

    if let Some(dir) = user_dir {
        if dir.exists() {
            let mut entries: Vec<_> = fs::read_dir(&dir)?
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("toml"))
                .collect();

            entries.sort();

            for path in entries {
                configs.push(load_file(path)?);
            }
        }
    }

    if let Some(root) = prefix_root {
        let path = root.join("config.toml");
        if path.exists() {
            configs.push(load_file(path)?);
        }
    }

    Ok(configs)
}

fn load_file(source: PathBuf) -> Result<ConfigLayer> {
    let path = source.as_path();
    let data = fs::read_to_string(path)
        .with_context(|| format!("failed to read config {}", path.display()))?;

    let config = toml::from_str(&data)
        .with_context(|| format!("failed to parse config {}", path.display()))?;

    Ok(ConfigLayer { source, config })
}
