use std::collections::HashMap;
use std::path::PathBuf;
use strum::EnumString;

use crate::prefix::layout::PrefixLayout;

/// Fully validated and normalized configuration.
///
/// All invariants are enforced:
/// - all references are resolved
/// - defaults are applied
/// - no optional fields where a value is required
#[derive(Debug, Clone)]
pub struct ResolvedConfig {
    pub wines: HashMap<String, ResolvedWine>,
    pub prefixes: HashMap<String, ResolvedPrefix>,
}

/// Resolved wine definition.
///
/// This is mostly identical to WineConfig, but guaranteed to be complete.
#[derive(Debug, Clone)]
pub struct ResolvedWine {
    pub wine: PathBuf,
    pub winetricks: Option<PathBuf>,
    pub version: Option<String>, // informational only
}

/// Architecture of a wine prefix.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum PrefixArch {
    Win32,
    #[default]
    Win64,
    Wow64,
}

/// Fully resolved prefix configuration.
///
/// All references are validated and defaults are applied.
#[derive(Debug, Clone)]
pub struct ResolvedPrefix {
    /// Name of the prefix (for diagnostics and logging).
    pub name: String,

    /// On-disk layout of the prefix.
    pub layout: PrefixLayout,

    /// Selected wine implementation.
    pub wine: ResolvedWineRef,

    /// Prefix architecture.
    pub arch: Option<PrefixArch>,

    /// Default executable inside the prefix, if any.
    pub exe: Option<String>,

    pub args: Vec<String>,

    pub variants: HashMap<String, ResolvedVariant>,

    /// Environment variables applied when running commands.
    pub env: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct ResolvedVariant {
    pub exe: Option<String>,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
}

/// Reference to a resolved wine definition.
#[derive(Debug, Clone)]
pub struct ResolvedWineRef {
    pub name: String,
    pub config: ResolvedWine,
}
