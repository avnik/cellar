use std::fmt::Write;

use crate::config::resolved::{PrefixArch, ResolvedConfig};
use crate::prefix::layout::PrefixLayout;

pub fn render_list(cfg: &ResolvedConfig) -> String {
    let mut out = String::new();

    writeln!(&mut out, "WINES").unwrap();
    writeln!(&mut out, "NAME       VERSION").unwrap();

    let mut wines: Vec<_> = cfg.wines.iter().collect();
    wines.sort_by(|a, b| a.0.cmp(b.0));

    for (name, wine) in wines {
        let version = wine.version.as_deref().unwrap_or("-");
        writeln!(&mut out, "{name:<10} {version}").unwrap();
    }

    writeln!(&mut out).unwrap();
    writeln!(&mut out, "PREFIXES").unwrap();
    writeln!(&mut out, "NAME       LAYOUT  WINE     ARCH").unwrap();

    let mut prefixes: Vec<_> = cfg.prefixes.iter().collect();
    prefixes.sort_by(|a, b| a.0.cmp(b.0));

    for (name, prefix) in prefixes {
        let layout = match prefix.layout {
            PrefixLayout::Modern { .. } => "modern",
            PrefixLayout::Legacy { .. } => "legacy",
            PrefixLayout::New { .. } => "new",
        };

        let arch = match prefix.arch {
            Some(PrefixArch::Win32) => "win32",
            Some(PrefixArch::Win64) => "win64",
            Some(PrefixArch::Wow64) => "wow64",
            None => "-",
        };

        writeln!(
            &mut out,
            "{name:<10} {layout:<7} {wine:<8} {arch}",
            wine = prefix.wine.name
        )
        .unwrap();
    }

    out
}
