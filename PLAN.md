## Cellar — Project Status

### Goal

A CLI utility for running games and applications with Wine and managing Wine prefixes.

Its workflow is conceptually similar to Docker:

```bash
cellar list
cellar run skyrim
cellar shell skyrim
cellar stop skyrim
cellar tricks skyrim corefonts
```

The managed units are Wine prefixes, not containers.

---

# Architecture

## Scope

### What Cellar does

* Manages Wine application launches
* Manages Wine prefixes
* Supports the Wine architectures `win32`, `win64`, and `wow64`
* Detects Wine version changes and upgrades prefixes
* Prepares the runtime environment
* Runs:
  * Wine
  * winetricks
  * a debugging shell

### What Cellar does not do

* Install Wine
* Manage Wine versions
* Provide a GUI
* Integrate directly with Lutris

---

# Configuration

## Configuration sources

Loaded in this order:

```text
CELLAR_CONFIG
~/.local/cellar/*.toml
<prefix>/config.toml
```

Later sources override earlier ones.

---

## Configuration format

TOML. Example:

```toml
[wines.stable]
wine = "/nix/store/.../bin/wine"
winetricks = "/nix/store/.../bin/winetricks"
version = "10.0"

[prefixes.skyrim]
path = "/games/skyrim"
wine = "stable"
arch = "win64"
exe = "C:\\Skyrim\\SkyrimSE.exe"

[prefixes.skyrim.env]
DXVK_LOG_LEVEL = "none"
```

---

# Prefix layouts

## Modern layout

```text
prefix/
├── state.toml
├── config.toml
└── game/
    ├── system.reg
    ├── drive_c/
    └── dosdevices/
```

`game/` is the actual `WINEPREFIX`.

---

## Legacy layout

```text
prefix/
├── system.reg
├── drive_c/
└── dosdevices/
```

The directory root is the `WINEPREFIX`.

---

## New layout (planned for `cellar new`)

```text
prefix/
```

The directory does not exist or has not been initialized yet.

---

# Implemented modules

## `config/load.rs`

Loads configuration files.

```rust
fn load_file(path: PathBuf) -> Result<ConfigLayer>
```

```rust
struct ConfigLayer {
    source: PathBuf,
    config: RawConfig,
}
```

---

## `config/merge.rs`

Configuration merge is implemented with these properties:

* Later values win
* Overrides produce warnings
* Source tracking is kept only for conflicts

Example warning:

```text
prefix 'skyrim': field 'exe' overridden
(/etc/cellar.toml -> ~/.local/cellar/local.toml)
```

The `merge_scalar(...)` helper handles `Option` fields.

---

## `config/validate.rs`

A basic validator is implemented.

```text
RawConfig
↓
validate_and_resolve(...)
↓
ResolvedConfig
```

Validation consumes `RawConfig` and minimizes cloning.

---

## `prefix/layout.rs`

Prefix layout detection is implemented.

```rust
detect_layout(path) -> PrefixLayout
```

```rust
enum PrefixLayout {
    Modern {
        root: PathBuf,
        wineprefix: PathBuf,
    },
    Legacy {
        wineprefix: PathBuf,
    },
    New {
        root: PathBuf,
    },
}
```

Helpers:

```rust
layout.root()
layout.wineprefix()
```

---

# Runtime model

## `ResolvedConfig`

After validation:

```rust
ResolvedConfig {
    wines: HashMap<...>,
    prefixes: HashMap<...>,
}
```

## `ResolvedWine`

```rust
struct ResolvedWine {
    wine: PathBuf,
    winetricks: Option<PathBuf>,
    version: Option<String>,
}
```

## `ResolvedPrefix`

```rust
struct ResolvedPrefix {
    name: String,
    layout: PrefixLayout,
    wine: ResolvedWineRef,
    arch: Option<PrefixArch>,
    exe: Option<String>,
    env: HashMap<String, String>,
}
```

`PrefixArch` should cover `win32`, `win64`, and `wow64` wherever the architecture is known or explicitly configured.

### Why `arch` is optional

For legacy prefixes, architecture cannot be reliably determined without analyzing `system.reg`. Therefore, use `Some(win32)`, `Some(win64)`, or `None` rather than an artificial `Unknown` variant.

---

# Nix packaging

## Structure

```text
nix/
├── package.nix
├── wrapper.nix
└── config.nix
```

## `package.nix`

Builds the unwrapped `cellar-unwrapped` package with Crane.

## `config.nix`

Generates `cellar.toml`. Parameters:

```nix
{
  defaultWines ? {
    stable = pkgs.wine;
    staging = pkgs.wineWow64Packages.staging;
    wow64 = pkgs.wineWow64Packages.stable;
  },

  extraWines ? {}
}
```

`extraWines` is merged over `defaultWines`, and the result is converted to TOML.

## `wrapper.nix`

Creates the `cellar` package with `makeShellWrapper` and sets:

```bash
CELLAR_CONFIG=<generated cellar.toml>
```

## Flake

Uses flake-parts and Crane. Packages:

```text
cellar-unwrapped
cellar
```

The default package is `cellar`.

## `devShell`

Exports:

```bash
CELLAR_CONFIG
RUST_BACKTRACE=1
```

This supports testing merge, validation, and list behavior without manually configuring the environment.

---

# Development roadmap

## Stage 1 — Complete `list`

CLI:

```bash
cellar list
```

Expected output:

```text
WINES
NAME       VERSION
stable     10.0
staging    10.1

PREFIXES
NAME       LAYOUT  WINE     ARCH
skyrim     modern  stable   win64
foo        legacy  stable   -
```

Tasks:

* Implement the subcommand
* Connect the full pipeline

---

## Stage 2 — Runtime environment builder

Create a `runtime/` module, for example:

```rust
struct Runtime {
    wine: PathBuf,
    env: HashMap<String, String>,
}
```

API:

```rust
prepare_runtime(prefix)
```

It must set `WINEPREFIX`, apply configured environment variables, and prepare the launch environment.

**Do not set `WINEARCH` for existing prefixes.**

---

## Stage 3 — `cellar shell`

```bash
cellar shell <prefix>
```

Launch the user's shell with the prepared environment, including `WINEPREFIX` and `PATH`, for debugging.

---

## Stage 4 — `cellar run`

```bash
cellar run <prefix> [args...]
```

1. Find the prefix.
2. Check the Wine version.
3. If needed, upgrade the prefix:

```bash
wine wineboot.exe /u
```

4. Run the configured executable or a user-supplied executable:

```bash
wine <exe>
```

---

## Stage 5 — `cellar stop`

```bash
cellar stop <prefix>
```

Gracefully shut down the prefix with:

```bash
wine wineboot.exe -k
```

---

## Stage 6 — `state.toml`

Create a prefix state module and store the Wine version:

```toml
wine_version = "10.0"
```

Possible future fields include `created_at` and `last_run`.

---

## Stage 7 — Wine upgrade detection

Before launch, compare the current Wine version with the stored version:

```rust
if current_version != stored_version {
    wine wineboot.exe /u
}
```

Update `state.toml` after a successful launch.

---

## Stage 8 — `cellar tricks`

```bash
cellar tricks <prefix> <args...>
```

Run `winetricks` from the selected Wine configuration. Require `wine.winetricks`; report an error if it is missing.

---

## Stage 9 — `cellar ps`

```bash
cellar ps <prefix> [ps args...]
```

Behave like standard `ps`, matching processes by the selected prefix in their environment. Show only processes associated with that prefix unless other filters are provided.

---

## Stage 10 — `cellar kill`

```bash
cellar kill <prefix> [-n|--dry-run] [-9]
```

Force-clean up a broken or hung session when `stop` is insufficient. Use the same prefix matching rules as `ps`. Support dry-run mode to show target processes without sending signals, and `-9` for forced termination.

---

## Stage 11 — `cellar new`

Create a modern layout:

```bash
cellar new skyrim
```

Create and initialize:

```text
prefix/
├── state.toml
├── config.toml
└── game/
```

`WINEARCH` is used only when creating a prefix.

---

## Stage 12 — `cellar doctor`

Check the prefix layout, broken symlinks, missing Wine, Wine version mismatches, and missing winetricks.

---

## Stage 13 — `cellar migrate`

```bash
cellar migrate <prefix>
```

Migrate a legacy layout to the modern layout.

---

# Technical debt and open questions

## 1. Default Wine selection

Prefixes currently must explicitly reference a Wine configuration. Decide whether to support a default and, if so, define the selection rule.

## 2. Prefix path contract

Check the current types. The validator assumes `prefix.path` exists; confirm that `RawConfig` contains this field.

## 3. Warnings API

Warnings currently live in the merge layer. A future `ValidationWarning` type could collect validation warnings.

## 4. JSON output

A future `cellar list --json` could support integrations.

---

A useful next task for an implementation agent is to complete `cellar list` end to end, including the CLI command, configuration loading, merging, validation, layout detection, and table output. Then build `runtime/` and the shared environment preparation needed by `run`, `shell`, `tricks`, `ps`, and `stop`.
