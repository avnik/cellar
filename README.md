# Cellar (of wines)

A CLI utility for running games and applications with Wine and managing Wine prefixes. Cellar is designed primarily with Nix/NixOS in mind.

Cellar helps you run applications in configured prefixes, open a shell in a prefix environment, run winetricks, and inspect prefix information. Wine and winetricks are installed separately and specified in the configuration.

> Cellar is under active development. Some commands are still scaffolding; check the current status and limitations below before use.

## Features

The current CLI includes:

- `list` — list configured prefixes;
- `info` — show information about a prefix;
- `run` — run the application configured for a prefix;
- `shell` — open a shell with the prefix environment;
- `stop` — gracefully stop Wine processes for a prefix;
- `tricks` — run winetricks for a prefix.

Configuration is loaded from TOML files and merged in layers, with later sources overriding earlier ones. Cellar can detect modern and legacy Wine prefix layouts.

## Requirements

- Linux;
- Wine available at the path specified in the configuration;
- winetricks for the `tricks` command;
- Rust toolchain to build from source.

The Nix flake provides the `cellar` and `cellar-unwrapped` packages, along with a development shell. Supported flake systems: `x86_64-linux` and `aarch64-linux`.

## Build and run

With a Rust toolchain:

```sh
cargo build --release
./target/release/cellar --help
```

With Nix:

```sh
nix develop
nix run . -- --help
```

## NixOS integration

The flake exposes `cellar` as an overridable package. Override its Wine packages in your NixOS configuration:

```nix
{ inputs, pkgs, ... }:
{
  environment.systemPackages = [
    (inputs.cellar.packages.${pkgs.system}.cellar.override {
      defaultWines = {
        stable = pkgs.wineWow64Packages.stable;
      };
      extraWines = {
        staging = pkgs.wineWow64Packages.staging;
      };
      winetricks = pkgs.winetricks;
    })
  ];
}
```

The override supplies the Wine packages and winetricks used by the generated configuration. Prefixes can be defined in TOML configuration files loaded by Cellar.

## Configuration

Cellar reads TOML files in this order:

1. The file specified by `CELLAR_CONFIG`, if set;
2. `*.toml` files in `~/.local/cellar/`, in lexicographical order;
3. `config.toml` in a prefix root, when loading configuration for a specific prefix.

Later values override earlier ones. Example configuration:

```toml
[wines.stable]
wine = "/usr/bin/wine"
winetricks = "/usr/bin/winetricks"

[prefixes.example]
path = "/path/to/example-prefix"
wine = "stable"
arch = "win64"
exe = "C:\\Games\\Example\\game.exe"

[prefixes.example.env]
DXVK_LOG_LEVEL = "none"

[[prefixes.example.variants]]
name = "loader"
exe = "C:\\Games\\Example\\loader.exe"
args = ["--enable-mods"]

[prefixes.example.variants.env]
EXAMPLE_LOADER = "enabled"
```

Set `wine`, `winetricks`, and executable paths to match your system. `winetricks` is only required for the `tricks` command. Use the name from `[prefixes.<name>]` when running a command.

`cellar run example` uses the prefix's default `exe` and `args`. Select a configured variant with `cellar run example --variant loader`; its executable replaces the default when set, and its arguments are isolated from the prefix's default arguments. Variant environment variables extend the prefix environment and override matching keys. Arguments after `--` are appended to the selected executable's configured arguments. An unknown variant is an error and exits with status 1.

## Commands

```sh
cellar list
cellar ps example
cellar ps example -- -f
cellar kill example
cellar kill example -9
cellar info example
cellar run example
cellar run example -- --windowed
cellar shell example
cellar tricks example corefonts
cellar stop example
```

Arguments after `--` are passed to the application for `run`, and to the system `ps` command for `ps`. The `ps` and `kill` commands select processes by the chosen prefix's `WINEPREFIX`. `kill` sends `SIGTERM` by default, or `SIGKILL` with `-9`. `stop` first runs `wineboot.exe -k`, then `wineserver -k` from the selected Wine installation. For detailed help, run `cellar --help` or `cellar <command> --help`.

## Prefix layouts

Cellar recognizes two existing layouts:

- **Modern:** the prefix directory contains `config.toml`, `state.toml`, and a `game/` subdirectory, which is the `WINEPREFIX`.
- **Legacy:** the directory root is the `WINEPREFIX` and contains `system.reg`, `drive_c/`, and `dosdevices/`.

Creating new prefixes and migrating legacy layouts are planned but not yet available.

## License

Cellar is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for details.

## Development

```sh
cargo fmt --check
cargo check
cargo test
```

See [PLAN.md](PLAN.md) for the current implementation status and roadmap, and [BACKLOG.md](BACKLOG.md) for upcoming tasks.
