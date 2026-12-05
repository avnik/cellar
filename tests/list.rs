use std::collections::HashMap;
use std::path::PathBuf;

use cellar::commands::list::render_list;
use cellar::config::resolved::{
    PrefixArch, ResolvedConfig, ResolvedPrefix, ResolvedWine, ResolvedWineRef,
};
use cellar::prefix::layout::PrefixLayout;

#[test]
fn renders_wines_and_prefixes_in_stable_order() {
    let cfg = ResolvedConfig {
        wines: HashMap::from([
            (
                "staging".to_string(),
                ResolvedWine {
                    wine: PathBuf::from("/nix/store/staging/bin/wine"),
                    winetricks: None,
                    version: Some("10.1".into()),
                },
            ),
            (
                "stable".to_string(),
                ResolvedWine {
                    wine: PathBuf::from("/nix/store/stable/bin/wine"),
                    winetricks: None,
                    version: Some("10.0".into()),
                },
            ),
        ]),
        prefixes: HashMap::from([(
            "skyrim".to_string(),
            ResolvedPrefix {
                name: "skyrim".into(),
                layout: PrefixLayout::Modern {
                    root: PathBuf::from("/games/skyrim"),
                    wineprefix: PathBuf::from("/games/skyrim/game"),
                },
                wine: ResolvedWineRef {
                    name: "stable".into(),
                    config: ResolvedWine {
                        wine: PathBuf::from("/nix/store/stable/bin/wine"),
                        winetricks: None,
                        version: Some("10.0".into()),
                    },
                },
                arch: Some(PrefixArch::Win64),
                exe: Some("C:\\Skyrim\\SkyrimSE.exe".into()),
                args: Vec::new(),
                variants: HashMap::new(),
                env: HashMap::new(),
            },
        )]),
    };

    let out = render_list(&cfg);
    assert_eq!(
        out,
        concat!(
            "WINES\n",
            "NAME       VERSION\n",
            "stable     10.0\n",
            "staging    10.1\n",
            "\n",
            "PREFIXES\n",
            "NAME       LAYOUT  WINE     ARCH\n",
            "skyrim     modern  stable   win64\n",
        )
    );
}
