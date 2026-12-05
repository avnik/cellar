use std::collections::HashMap;
use std::path::PathBuf;

use cellar::commands::stop::build_stop_command;
use cellar::config::resolved::{PrefixArch, ResolvedPrefix, ResolvedWine, ResolvedWineRef};
use cellar::runtime::Runtime;

#[test]
fn builds_stop_command_for_wineboot_k() {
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
                winetricks: None,
                version: Some("10.0".into()),
            },
        },
        arch: Some(PrefixArch::Win64),
        exe: None,
        args: Vec::new(),
        variants: HashMap::new(),
        env: HashMap::new(),
    };

    let cmd = build_stop_command(&runtime, &prefix);

    assert_eq!(
        cmd.get_program(),
        std::path::Path::new("/nix/store/wine/bin/wine")
    );
    let args: Vec<_> = cmd
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args, vec!["wineboot.exe".to_string(), "-k".to_string()]);

    let wineserver = cellar::commands::stop::build_wineserver_stop_command(&runtime);
    assert_eq!(
        wineserver.get_program(),
        std::path::Path::new("/nix/store/wine/bin/wineserver")
    );
    let args: Vec<_> = wineserver
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args, vec!["-k".to_string()]);
}
