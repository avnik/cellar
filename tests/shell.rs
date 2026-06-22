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

    let cmd = build_shell_command(&runtime, Some(PathBuf::from("/bin/zsh")));

    assert_eq!(cmd.get_program(), std::path::Path::new("/bin/zsh"));
    assert_eq!(cmd.get_envs().count(), 2);
}
