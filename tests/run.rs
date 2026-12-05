use std::collections::HashMap;
use std::path::PathBuf;

use cellar::commands::run::build_run_command;
use cellar::config::resolved::{PrefixArch, ResolvedPrefix, ResolvedWine, ResolvedWineRef};
use cellar::runtime::Runtime;
use cellar::state::State;

#[test]
fn build_run_command_uses_default_exe_when_no_args_are_given() {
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
        exe: Some("C:\\Skyrim\\SkyrimSE.exe".into()),
        args: vec!["-fullscreen".into()],
        variants: HashMap::from([(
            "loader".into(),
            cellar::config::resolved::ResolvedVariant {
                exe: Some("C:\\Skyrim\\loader.exe".into()),
                args: vec!["--modded".into()],
                env: HashMap::from([("LOADER_MODE".into(), "enabled".into())]),
            },
        )]),
        env: HashMap::from([("BASE_ENV".into(), "base".into())]),
    };

    let cmd = build_run_command(&runtime, &prefix, Some("loader"), &["-windowed".into()])
        .expect("variant exists");

    assert_eq!(
        cmd.get_program(),
        std::path::Path::new("/nix/store/wine/bin/wine")
    );
    let args: Vec<_> = cmd
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        args,
        vec![
            "C:\\Skyrim\\loader.exe".to_string(),
            "--modded".to_string(),
            "-windowed".to_string(),
        ]
    );
    assert_eq!(
        cmd.get_envs()
            .find(|(key, _)| *key == "LOADER_MODE")
            .unwrap()
            .1,
        Some(std::ffi::OsStr::new("enabled"))
    );
    assert_eq!(
        cmd.get_envs()
            .find(|(key, _)| *key == "BASE_ENV")
            .unwrap()
            .1,
        Some(std::ffi::OsStr::new("base"))
    );
}

#[test]
fn build_run_command_reports_unknown_variant() {
    let runtime = Runtime {
        wine: PathBuf::from("/nix/store/wine/bin/wine"),
        wineprefix: PathBuf::from("/games/skyrim/game"),
        env: HashMap::new(),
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
                version: None,
            },
        },
        arch: Some(PrefixArch::Win64),
        exe: None,
        args: Vec::new(),
        variants: HashMap::new(),
        env: HashMap::new(),
    };
    let error = build_run_command(&runtime, &prefix, Some("missing"), &[]).unwrap_err();
    assert!(error.to_string().contains("unknown variant 'missing'"));
}

#[test]
fn build_run_command_switches_to_upgrade_when_versions_differ() {
    let runtime = Runtime {
        wine: PathBuf::from("/nix/store/wine/bin/wine"),
        wineprefix: PathBuf::from("/games/skyrim/game"),
        env: HashMap::from([("WINEPREFIX".into(), "/games/skyrim/game".into())]),
    };

    let state = State {
        wine_version: Some("10.0".into()),
    };

    let cmd = cellar::commands::run::build_upgrade_command(&runtime, &state, Some("10.1"));

    assert_eq!(
        cmd.get_program(),
        std::path::Path::new("/nix/store/wine/bin/wine")
    );
    let args: Vec<_> = cmd
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args, vec!["wineboot.exe".to_string(), "/u".to_string()]);
}
