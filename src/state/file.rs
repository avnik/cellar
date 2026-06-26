use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub wine_version: Option<String>,
}

pub fn load(path: &Path) -> Result<State> {
    let data = fs::read_to_string(path)?;
    Ok(toml::from_str(&data)?)
}

pub fn save(state: &State, path: &Path) -> Result<()> {
    let mut data = toml::to_string(state)?;
    if !data.ends_with('\n') {
        data.push('\n');
    }

    fs::write(path, data)?;
    Ok(())
}
