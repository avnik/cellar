use std::collections::HashMap;
use std::path::PathBuf;

use cellar::commands::shell::build_shell_command;
use cellar::runtime::Runtime;

#[test]
fn builds_shell_command_with_runtime_env() {
    let runtime = Runtime {
        wine: PathBuf::from("/nix/store/wine/bin/wine"),
        wineprefix: PathBuf::from("/games/skyrim/game"),
        env: HashMap::from([
            ("WINEPREFIX".into(), "/games/skyrim/game".into()),
            ("DXVK_LOG_LEVEL".into(), "none".into()),
        ]),
    };

    let cmd = build_shell_command(
        &runtime,
        Some(PathBuf::from("/bin/zsh")),
        "skyrim",
        Some(PathBuf::from("/nix/store/winetricks/bin/winetricks")),
    );

    assert_eq!(cmd.get_program(), std::path::Path::new("/bin/zsh"));
    let env: HashMap<_, _> = cmd
        .get_envs()
        .map(|(key, value)| {
            (
                key.to_string_lossy().into_owned(),
                value.map(|value| value.to_string_lossy().into_owned()),
            )
        })
        .collect();
    assert_eq!(
        env.get("WINEPREFIX").unwrap().as_deref(),
        Some("/games/skyrim/game")
    );
    assert_eq!(env.get("DXVK_LOG_LEVEL").unwrap().as_deref(), Some("none"));
    assert_eq!(
        env.get("PS1").unwrap().as_deref(),
        Some("[cellar:skyrim] $PS1")
    );
    let path = env.get("PATH").unwrap().as_ref().unwrap();
    let path_entries: Vec<_> = std::env::split_paths(path).collect();
    assert_eq!(path_entries[0], PathBuf::from("/nix/store/wine/bin"));
    assert_eq!(path_entries[1], PathBuf::from("/nix/store/winetricks/bin"));
}

#[test]
fn runs_shell_with_runtime_env() {
    let runtime = Runtime {
        wine: PathBuf::from("/nix/store/wine/bin/wine"),
        wineprefix: PathBuf::from("/games/skyrim/game"),
        env: HashMap::from([
            ("WINEPREFIX".into(), "/games/skyrim/game".into()),
            ("CELLAR_SHELL_TEST".into(), "present".into()),
        ]),
    };

    let status = cellar::commands::shell::run_shell_command(
        &runtime,
        Some(PathBuf::from("/bin/sh")),
        "skyrim",
        None,
    )
    .expect("run shell");

    assert!(status.success());
}
