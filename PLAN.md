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

### Current implementation status

Implemented CLI commands: `list`, `run`, `shell`, `stop`, `tricks`, `info`, `ps`, and `kill`. Configuration loading, merging, validation, modern/legacy layout detection, runtime environment setup, application variants, process lookup by `WINEPREFIX`, and basic Nix packaging are implemented.

`stop` runs `wineboot.exe -k` followed by `wineserver -k`, but this does not reliably terminate every process. Treat shutdown cleanup as the highest-priority unfinished item. `tricks` and `info` still need end-to-end CLI verification/implementation; `run` and other command behavior also need integration-level validation.

Not implemented: `new`, `doctor`, and `migrate`. Wine version upgrade detection/state persistence, a default Wine selection rule, and first-class `wow64` coverage remain incomplete.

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

## Stage 5 — `cellar stop` shutdown reliability

```bash
cellar stop <prefix>
```

The command currently runs `wine wineboot.exe -k` and then `wineserver -k`. This sequence still leaves some processes alive, so shutdown is not complete.

Next work:

* Reproduce with a prefix that has a running application and record which processes remain.
* Check process matching and `WINEPREFIX` identity against `cellar ps <prefix>`.
* Determine whether remaining processes belong to Wine, a launcher, or child processes with different/missing environment values.
* Keep graceful shutdown semantics. Do not silently turn `stop` into brute-force cleanup; `kill` is the force-cleanup command.
* Add integration coverage proving that targeted processes exit or report any remaining PIDs clearly.

---

## Stage 6 — `state.toml` and Wine version tracking

A state module and version comparison helpers exist, but the full `run` lifecycle must be verified: persist the selected Wine version after a successful launch and upgrade the prefix before launch when versions differ.

Create or complete prefix state handling and store the Wine version:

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

Implemented: `cellar ps <prefix> [-- <ps args...>]` scans process environments for the selected `WINEPREFIX` and forwards matching PIDs to the system `ps` command. Review matching precision and empty-result output as part of shutdown diagnostics.

---

## Stage 10 — `cellar kill`

Implemented: `cellar kill <prefix>` sends `SIGTERM`; `cellar kill <prefix> -9` sends `SIGKILL` to processes matched by the selected prefix environment. The planned `--dry-run` option is not implemented yet.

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

The next implementation priority is to diagnose why `cellar stop` leaves processes running and make its graceful shutdown observable and reliable. Then complete `tricks` and `info` end to end, verify Wine-version state/upgrade behavior, and implement the remaining lifecycle commands (`new`, `doctor`, and `migrate`).
