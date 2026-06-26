use anyhow::Result;
use std::path::Path;

mod file;

pub use file::State;

pub fn needs_upgrade(current_version: Option<&str>, state: &State) -> bool {
    current_version != state.wine_version.as_deref()
}

impl State {
    pub fn load(path: &Path) -> Result<Self> {
        file::load(path)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        file::save(self, path)
    }
}
