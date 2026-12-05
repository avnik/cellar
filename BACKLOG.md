# Cellar Backlog

> Source of truth: `PLAN.md`. This backlog is the execution order.

## P0: Core Flow

1. `list` end-to-end.
   - clap command
   - config load -> merge -> validate -> layout detection -> table output

2. Runtime core.
   - `runtime/`
   - build env
   - set `WINEPREFIX`
   - apply config env
   - keep `WINEARCH` out of existing prefixes
   - model `win32`, `win64`, `wow64`

3. `shell`.
   - spawn shell with prepared runtime env

4. `run`.
   - find prefix
   - pick wine
   - detect wine version mismatch
   - upgrade via `wineboot.exe /u`
   - launch exe

5. `stop`.
   - normal prefix shutdown
   - `wine wineboot.exe -k`

6. `state.toml` + upgrade detection.
   - store `wine_version`
   - compare before `run`
   - update after successful run

## P1: Process Tools

7. `tricks`.
   - run `winetricks`
   - require `wine.winetricks`

8. `ps`.
   - like normal `ps`
   - match by prefix env
   - show only processes for chosen prefix

9. `kill`.
   - brute-force cleanup for broken sessions
   - same prefix matching as `ps`
   - `--dry-run/-n`
   - `-9`

## P2: Prefix Lifecycle

10. `new`.
    - create modern layout
    - init prefix
    - only place for `WINEARCH`

11. `doctor`.
    - layout
    - broken symlink
    - missing wine
    - version mismatch
    - missing winetricks

12. `migrate`.
    - legacy -> modern

## P3: Polish

13. `wow64` as first-class arch.
    - wire through config, validate, runtime, docs

14. Default wine rule.
    - decide whether prefix may omit explicit wine ref

15. `prefix.path` contract.
    - confirm field stays required in `RawConfig`

16. Optional JSON output.
    - future `cellar list --json`
