use std::collections::HashMap;
use std::path::PathBuf;

use cellar::commands::tricks::build_tricks_command;
use cellar::config::resolved::{PrefixArch, ResolvedPrefix, ResolvedWine, ResolvedWineRef};
use cellar::runtime::Runtime;

#[test]
fn builds_tricks_command_from_selected_winetricks() {
    let runtime = Runtime {
        wine: PathBuf::from("/nix/store/wine/bin/wine"),
        wineprefix: PathBuf::from("/games/skyrim/game"),
        env: HashMap::from([("WINEPREFIX".into(), "/games/skyrim/game".into())]),
    };

    let prefix = ResolvedPrefix {
        name: "skyrim".into(),
        layout: cellar::prefix::layout::PrefixLayout::Modern {
            root: PathBuf::from("/games/skyrim"),
            wineprefix: PathBuf::from("/games/skyrim/game"),
        },
        wine: ResolvedWineRef {
            name: "stable".into(),
            config: ResolvedWine {
                wine: PathBuf::from("/nix/store/wine/bin/wine"),
                winetricks: Some(PathBuf::from("/nix/store/winetricks/bin/winetricks")),
                version: Some("10.0".into()),
            },
        },
        arch: Some(PrefixArch::Win64),
        exe: None,
        args: Vec::new(),
        variants: HashMap::new(),
        env: HashMap::from([("DXVK_LOG_LEVEL".into(), "none".into())]),
    };

    let cmd = build_tricks_command(&runtime, &prefix, &["corefonts".into()]).expect("build cmd");

    assert_eq!(
        cmd.get_program(),
        std::path::Path::new("/nix/store/winetricks/bin/winetricks")
    );
    let args: Vec<_> = cmd
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args, vec!["corefonts".to_string()]);
}
