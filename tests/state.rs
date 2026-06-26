use std::fs;

use cellar::state::{needs_upgrade, State};

#[test]
fn writes_state_toml_with_wine_version() {
    let dir = std::env::temp_dir().join(format!("cellar-state-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");

    let path = dir.join("state.toml");
    let state = State {
        wine_version: Some("10.0".into()),
    };

    state.save(&path).expect("save state");

    let content = fs::read_to_string(&path).expect("read state");
    assert_eq!(content, "wine_version = \"10.0\"\n");
}

#[test]
fn detects_upgrade_when_versions_differ() {
    let state = State {
        wine_version: Some("10.0".into()),
    };

    assert!(needs_upgrade(Some("10.1"), &state));
    assert!(!needs_upgrade(Some("10.0"), &state));
}
