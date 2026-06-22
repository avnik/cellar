use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub enum PrefixLayout {
    /// Fully initialized modern layout
    Modern { root: PathBuf, wineprefix: PathBuf },

    /// Legacy layout where root *is* the wineprefix
    Legacy { wineprefix: PathBuf },

    /// Prefix does not exist yet (`cellar new` case)
    New { root: PathBuf },
}

impl PrefixLayout {
    pub fn wineprefix(&self) -> &Path {
        match self {
            PrefixLayout::Modern { wineprefix, .. } => wineprefix,
            PrefixLayout::Legacy { wineprefix } => wineprefix,
            PrefixLayout::New { root } => root,
        }
    }

    pub fn root(&self) -> &Path {
        match self {
            PrefixLayout::Modern { root, .. } => root,
            PrefixLayout::Legacy { wineprefix } => wineprefix,
            PrefixLayout::New { root } => root,
        }
    }

    pub fn is_new(&self) -> bool {
        matches!(self, PrefixLayout::New { .. })
    }
}

fn is_wineprefix(dir: &Path) -> bool {
    dir.join("system.reg").is_file()
        && dir.join("drive_c").is_dir()
        && dir.join("dosdevices").is_dir()
        && dir.join("dosdevices/c:").exists()
}

pub fn detect_layout(root: &Path) -> Result<PrefixLayout> {
    if !root.exists() {
        // cellar new case
        return Ok(PrefixLayout::New {
            root: root.to_path_buf(),
        });
    }

    if !root.is_dir() {
        anyhow::bail!("prefix root is not a directory");
    }

    // --- modern ---
    let game = root.join("game");
    if game.is_dir() && is_wineprefix(&game) {
        return Ok(PrefixLayout::Modern {
            root: root.to_path_buf(),
            wineprefix: game,
        });
    }

    // --- legacy ---
    if is_wineprefix(root) {
        return Ok(PrefixLayout::Legacy {
            wineprefix: root.to_path_buf(),
        });
    }

    bail!("directory exists but does not look like a wine prefix (neither modern nor legacy)");
}
