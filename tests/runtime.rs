use std::collections::HashMap;
use std::path::PathBuf;

use cellar::config::resolved::{PrefixArch, ResolvedPrefix, ResolvedWine, ResolvedWineRef};
use cellar::prefix::layout::PrefixLayout;
use cellar::runtime::prepare_runtime;

#[test]
fn prepares_wineprefix_and_env_without_winearch_for_existing_prefix() {
    let prefix = ResolvedPrefix {
        name: "skyrim".into(),
        layout: PrefixLayout::Modern {
            root: PathBuf::from("/games/skyrim"),
            wineprefix: PathBuf::from("/games/skyrim/game"),
        },
        wine: ResolvedWineRef {
            name: "stable".into(),
            config: ResolvedWine {
                wine: PathBuf::from("/nix/store/wine/bin/wine"),
                winetricks: None,
                version: Some("10.0".into()),
            },
        },
        arch: Some(PrefixArch::Win64),
        exe: None,
        args: Vec::new(),
        variants: HashMap::new(),
        env: HashMap::from([("DXVK_LOG_LEVEL".into(), "none".into())]),
    };

    let runtime = prepare_runtime(&prefix).expect("runtime should build");

    assert_eq!(runtime.wine, PathBuf::from("/nix/store/wine/bin/wine"));
    assert_eq!(
        runtime.env.get("WINEPREFIX"),
        Some(&"/games/skyrim/game".to_string())
    );
    assert_eq!(runtime.env.get("DXVK_LOG_LEVEL"), Some(&"none".to_string()));
    assert!(!runtime.env.contains_key("WINEARCH"));
}
