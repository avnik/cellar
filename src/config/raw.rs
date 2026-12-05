use std::collections::HashMap;
use std::path::PathBuf;

use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub struct RawConfig {
    #[serde(default)]
    pub wines: HashMap<String, WineConfig>,

    #[serde(default)]
    pub prefixes: HashMap<String, PrefixConfig>,
}

#[derive(Debug, Deserialize)]
pub struct WineConfig {
    pub wine: PathBuf,
    pub winetricks: Option<PathBuf>,

    #[serde(default)]
    pub version: Option<String>, // informational only
}

#[derive(Debug, Deserialize, Default)]
pub struct PrefixConfig {
    pub wine: Option<String>,
    pub arch: Option<String>,
    pub exe: Option<String>,
    pub path: Option<PathBuf>,

    #[serde(default)]
    pub args: Vec<String>,

    #[serde(default)]
    pub env: HashMap<String, String>,

    #[serde(default)]
    pub variants: Vec<VariantConfig>,
}

#[derive(Debug, Deserialize, Default)]
pub struct VariantConfig {
    pub name: String,
    pub exe: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
}
