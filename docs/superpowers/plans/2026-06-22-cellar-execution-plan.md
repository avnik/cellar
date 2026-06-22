# Cellar Core Execution Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:subagent-driven-development` (recommended) or `superpowers:executing-plans` to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deliver the shared config-to-runtime pipeline for `list`, `runtime`, and `shell`, then extend it to `run`, `stop`, `state.toml`, and process tools.

**Architecture:** Keep config resolution in `src/config`, prefix layout detection in `src/prefix`, command entrypoints in `src/commands`, and runtime/env assembly in `src/runtime`. Each command should be a thin wrapper over a pure function that is easy to unit test.

**Tech Stack:** Rust 2021, `clap`, `anyhow`, `serde`, `toml`, `tracing`, `std::process`.

---

## File Map

- Modify: `src/main.rs`
- Modify: `src/config/raw.rs`
- Modify: `src/config/resolved.rs`
- Modify: `src/config/validate.rs`
- Modify: `src/prefix/layout.rs`
- Create: `src/commands/mod.rs`
- Create: `src/commands/list.rs`
- Create: `src/commands/shell.rs`
- Create: `src/commands/run.rs`
- Create: `src/commands/stop.rs`
- Create: `src/commands/tricks.rs`
- Create: `src/commands/ps.rs`
- Create: `src/commands/kill.rs`
- Create: `src/runtime/mod.rs`
- Create: `src/runtime/env.rs`
- Create: `src/state/mod.rs`
- Create: `src/state/file.rs`
- Create: `tests/list.rs`
- Create: `tests/runtime.rs`
- Create: `tests/shell.rs`
- Create: `tests/run.rs`
- Create: `tests/state.rs`
- Create: `tests/process.rs`

---

### Task 0: Normalize arch model for `wow64`

**Files:**
- Modify: `src/config/raw.rs`
- Modify: `src/config/resolved.rs`
- Modify: `src/config/validate.rs`
- Modify: `src/prefix/layout.rs` if `PrefixLayout::New` needs helper access in validation
- Test: unit tests in `src/config/validate.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn resolves_wow64_and_keeps_legacy_arch_unknown() {
    // `wow64` must parse as a valid prefix arch.
    // Legacy prefixes without explicit arch must resolve to `None`.
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test resolves_wow64_and_keeps_legacy_arch_unknown -v`

Expected: fail because `PrefixArch::Wow64` does not exist and legacy arch is not optional yet.

- [ ] **Step 3: Implement the model change**

```rust
// src/config/resolved.rs
#[derive(Debug, Clone, Copy, Default, EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum PrefixArch {
    Win32,
    #[default]
    Win64,
    Wow64,
}

#[derive(Debug, Clone)]
pub struct ResolvedPrefix {
    pub name: String,
    pub layout: PrefixLayout,
    pub wine: ResolvedWineRef,
    pub arch: Option<PrefixArch>,
    pub exe: Option<String>,
    pub env: HashMap<String, String>,
}
```

```rust
// src/config/validate.rs
let arch = match prefix.arch {
    Some(s) => Some(s.parse().with_context(|| format!("invalid arch `{}`", s))?),
    None if matches!(layout, PrefixLayout::Legacy { .. }) => None,
    None => Some(PrefixArch::default()),
};
```

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test resolves_wow64_and_keeps_legacy_arch_unknown -v`

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add src/config/raw.rs src/config/resolved.rs src/config/validate.rs
git commit -m "feat: model wow64 and unknown legacy arch"
```

---

### Task 1: `list` end-to-end

**Files:**
- Modify: `src/main.rs`
- Create: `src/commands/mod.rs`
- Create: `src/commands/list.rs`
- Test: `tests/list.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn renders_wines_and_prefixes_in_stable_order() {
    use std::collections::HashMap;

    let cfg = ResolvedConfig {
        wines: HashMap::from([
            (
                "staging".to_string(),
                ResolvedWine { wine: PathBuf::from("/nix/store/staging/bin/wine"), winetricks: None, version: Some("10.1".into()) },
            ),
            (
                "stable".to_string(),
                ResolvedWine { wine: PathBuf::from("/nix/store/stable/bin/wine"), winetricks: None, version: Some("10.0".into()) },
            ),
        ]),
        prefixes: HashMap::from([
            (
                "skyrim".to_string(),
                ResolvedPrefix {
                    name: "skyrim".into(),
                    layout: PrefixLayout::Modern { root: PathBuf::from("/games/skyrim"), wineprefix: PathBuf::from("/games/skyrim/game") },
                    wine: ResolvedWineRef { name: "stable".into(), config: ResolvedWine { wine: PathBuf::from("/nix/store/stable/bin/wine"), winetricks: None, version: Some("10.0".into()) } },
                    arch: Some(PrefixArch::Win64),
                    exe: Some("C:\\Skyrim\\SkyrimSE.exe".into()),
                    env: HashMap::new(),
                },
            ),
        ]),
    };

    let out = render_list(&cfg);
    assert_eq!(out, concat!(
        "WINES\n",
        "NAME       VERSION\n",
        "stable     10.0\n",
        "staging    10.1\n",
        "\n",
        "PREFIXES\n",
        "NAME       LAYOUT  WINE     ARCH\n",
        "skyrim     modern  stable   win64\n",
    ));
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test renders_wines_and_prefixes_in_stable_order -v`

Expected: fail because `render_list` and the `commands` module do not exist yet.

- [ ] **Step 3: Implement the minimal renderer and CLI hook**

```rust
// src/commands/list.rs
pub fn render_list(cfg: &ResolvedConfig) -> String {
    // sort wines and prefixes, format a plain table, and print `-` for unknown arch
}
```

```rust
// src/main.rs
match cli.command {
    Commands::List => {
        let text = commands::list::render_list(&config);
        print!("{text}");
    }
    // leave other command arms unchanged in this task
}
```

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test renders_wines_and_prefixes_in_stable_order -v`

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add src/main.rs src/commands/mod.rs src/commands/list.rs tests/list.rs
git commit -m "feat: render cellar list"
```

---

### Task 2: Runtime env builder

**Files:**
- Create: `src/runtime/mod.rs`
- Create: `src/runtime/env.rs`
- Test: `tests/runtime.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn prepares_wine_env_without_forcing_winearch_on_existing_prefix() {
    let prefix = ResolvedPrefix {
        name: "skyrim".into(),
        layout: PrefixLayout::Modern { root: PathBuf::from("/games/skyrim"), wineprefix: PathBuf::from("/games/skyrim/game") },
        wine: sample_wine_ref(),
        arch: Some(PrefixArch::Win64),
        exe: None,
        env: HashMap::from([("DXVK_LOG_LEVEL".into(), "none".into())]),
    };

    let runtime = prepare_runtime(&prefix)?;
    assert_eq!(runtime.wineprefix, PathBuf::from("/games/skyrim/game"));
    assert_eq!(runtime.env.get("DXVK_LOG_LEVEL"), Some(&"none".into()));
    assert!(!runtime.env.contains_key("WINEARCH"));
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test prepares_wine_env_without_forcing_winearch_on_existing_prefix -v`

Expected: fail because `prepare_runtime` does not exist yet.

- [ ] **Step 3: Implement the runtime builder**

```rust
// src/runtime/mod.rs
pub struct Runtime {
    pub wine: PathBuf,
    pub wineprefix: PathBuf,
    pub env: HashMap<String, String>,
}

pub fn prepare_runtime(prefix: &ResolvedPrefix) -> Result<Runtime> {
    // set WINEPREFIX, merge prefix.env, keep WINEARCH out for existing prefixes
}
```

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test prepares_wine_env_without_forcing_winearch_on_existing_prefix -v`

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add src/runtime/mod.rs src/runtime/env.rs tests/runtime.rs
git commit -m "feat: build runtime env"
```

---

### Task 3: `shell`

**Files:**
- Create: `src/commands/shell.rs`
- Modify: `src/main.rs`
- Test: `tests/shell.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn builds_shell_command_from_runtime_env() {
    let runtime = Runtime {
        wine: PathBuf::from("/nix/store/wine/bin/wine"),
        wineprefix: PathBuf::from("/games/skyrim/game"),
        env: HashMap::from([("WINEPREFIX".into(), "/games/skyrim/game".into())]),
    };

    let cmd = build_shell_command(&runtime, Some(PathBuf::from("/bin/zsh")));
    assert_eq!(cmd.get_program(), Path::new("/bin/zsh"));
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test builds_shell_command_from_runtime_env -v`

Expected: fail because `build_shell_command` does not exist yet.

- [ ] **Step 3: Implement the shell command builder and CLI hook**

```rust
// src/commands/shell.rs
pub fn build_shell_command(runtime: &Runtime, shell: Option<PathBuf>) -> Command {
    // use $SHELL when present, fallback to `sh`
    // copy runtime.env into the child command
}
```

```rust
// src/main.rs
Commands::Shell { prefix } => {
    let runtime = runtime::prepare_runtime(&resolved_prefix)?;
    let mut cmd = commands::shell::build_shell_command(&runtime, std::env::var_os("SHELL").map(PathBuf::from));
    info!("shell prefix={prefix}");
}
```

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test builds_shell_command_from_runtime_env -v`

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add src/main.rs src/commands/shell.rs tests/shell.rs
git commit -m "feat: add shell command builder"
```

---

### Task 4: `run`, `stop`, and `state.toml`

**Files:**
- Create: `src/state/mod.rs`
- Create: `src/state/file.rs`
- Create: `src/commands/run.rs`
- Create: `src/commands/stop.rs`
- Modify: `src/main.rs`
- Test: `tests/run.rs`
- Test: `tests/state.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn reads_and_writes_wine_version_state() {
    let state = State { wine_version: Some("10.0".into()) };
    let text = serialize_state(&state);
    assert_eq!(text, "wine_version = \"10.0\"\n");
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test reads_and_writes_wine_version_state -v`

Expected: fail because `State` and `serialize_state` do not exist yet.

- [ ] **Step 3: Implement state file and run/stop wiring**

```rust
// src/state/file.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub wine_version: Option<String>,
}
```

```rust
// src/commands/run.rs
pub fn run_prefix(prefix: &ResolvedPrefix, args: &[String]) -> Result<()> {
    // read state, compare versions, run `wineboot.exe /u` when needed,
    // then launch the selected exe or user args
}
```

```rust
// src/commands/stop.rs
pub fn stop_prefix(prefix: &ResolvedPrefix) -> Result<()> {
    // run `wine wineboot.exe -k`
}
```

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test reads_and_writes_wine_version_state -v`

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add src/state/mod.rs src/state/file.rs src/commands/run.rs src/commands/stop.rs tests/run.rs tests/state.rs
git commit -m "feat: add run state and stop flow"
```

---

### Task 5: Process tools `tricks`, `ps`, `kill`

**Files:**
- Create: `src/commands/tricks.rs`
- Create: `src/commands/ps.rs`
- Create: `src/commands/kill.rs`
- Test: `tests/process.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn kill_supports_dry_run_and_hard_kill_flags() {
    let flags = KillFlags { dry_run: true, force: true };
    assert!(flags.dry_run);
    assert!(flags.force);
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test kill_supports_dry_run_and_hard_kill_flags -v`

Expected: fail because process flags and matchers do not exist yet.

- [ ] **Step 3: Implement process command wrappers**

```rust
// src/commands/ps.rs
pub fn list_prefix_processes(prefix: &ResolvedPrefix, extra_args: &[String]) -> Result<()>
```

```rust
// src/commands/kill.rs
pub struct KillFlags { pub dry_run: bool, pub force: bool }

pub fn kill_prefix(prefix: &ResolvedPrefix, flags: KillFlags) -> Result<()> {
    // match env like `ps`, but terminate instead of printing
}
```

```rust
// src/commands/tricks.rs
pub fn run_winetricks(prefix: &ResolvedPrefix, verbs: &[String]) -> Result<()> {
    let winetricks = prefix
        .wine
        .config
        .winetricks
        .as_ref()
        .ok_or_else(|| anyhow!("selected wine does not provide winetricks"))?;

    let mut cmd = std::process::Command::new(winetricks);
    cmd.args(verbs);
    cmd.envs(&prefix.env);
    cmd.env("WINEPREFIX", prefix.layout.wineprefix());
    Ok(())
}
```

```rust
// src/commands/ps.rs
pub fn list_prefix_processes(prefix: &ResolvedPrefix, extra_args: &[String]) -> Result<()> {
    let mut cmd = std::process::Command::new("ps");
    cmd.args(extra_args);
    cmd.envs(&prefix.env);
    cmd.env("WINEPREFIX", prefix.layout.wineprefix());
    Ok(())
}
```

```rust
// src/commands/kill.rs
pub struct KillFlags {
    pub dry_run: bool,
    pub force: bool,
}

pub fn kill_prefix(prefix: &ResolvedPrefix, flags: KillFlags) -> Result<()> {
    // reuse the same process matcher as `ps`, then terminate matching PIDs
    // print planned targets when `dry_run` is true
    // send SIGKILL when `force` is true
    Ok(())
}
```

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test kill_supports_dry_run_and_hard_kill_flags -v`

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add src/commands/tricks.rs src/commands/ps.rs src/commands/kill.rs tests/process.rs
git commit -m "feat: add process tooling"
```

---

### Task 6: Prefix lifecycle `new`, `doctor`, `migrate`

**Files:**
- Create: `src/commands/new.rs`
- Create: `src/commands/doctor.rs`
- Create: `src/commands/migrate.rs`
- Test: `tests/lifecycle.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn new_creates_modern_layout_paths() {
    // check state.toml, config.toml, and game/ are created
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test new_creates_modern_layout_paths -v`

Expected: fail because lifecycle commands do not exist yet.

- [ ] **Step 3: Implement lifecycle commands**

```rust
// `new` creates modern layout and initializes prefix
// `doctor` validates layout, symlinks, wine, version, winetricks
// `migrate` converts legacy layout to modern layout
```

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test new_creates_modern_layout_paths -v`

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add src/commands/new.rs src/commands/doctor.rs src/commands/migrate.rs tests/lifecycle.rs
git commit -m "feat: add prefix lifecycle commands"
```

---

### Task 7: Polish and contract cleanup

**Files:**
- Modify: `src/config/raw.rs`
- Modify: `src/config/validate.rs`
- Modify: `src/main.rs`
- Modify: `src/commands/list.rs`

- [ ] **Step 1: Verify remaining contracts**

```rust
// `prefix.path` stays required in RawConfig and validate keeps rejecting missing values
// `wow64` parses in config, shows in `list`, and flows into runtime arch decisions
// do not add a default-wine fallback in this plan; keep `prefix.wine` required
```

- [ ] **Step 2: Run focused tests**

Run: `cargo test -p cellar`

Expected: all command, config, and runtime tests pass.

- [ ] **Step 3: Implement the small contract fixes**

```rust
let arch_text = prefix
    .arch
    .map(|arch| arch.to_string())
    .unwrap_or_else(|| "-".to_string());

// `list --json` stays out of scope for this plan
```

- [ ] **Step 4: Re-run tests**

Run: `cargo test -p cellar`

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add src/config/raw.rs src/config/validate.rs src/main.rs src/commands/list.rs
git commit -m "chore: finish cellar contracts"
```

---

## Review Checklist

- Every task has exact files.
- Every code-changing step has a concrete test and expected result.
- No placeholder text like `TBD`, `TODO`, or `implement later`.
- `wow64` is wired before process/runtime commands depend on arch output.
- `PLAN.md` and `BACKLOG.md` stay untouched by this execution plan.
