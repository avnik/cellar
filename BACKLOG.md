# Cellar Backlog

> Source of truth: `PLAN.md`. Items are ordered by priority and current project state.

## P0: Reliable Core Flow

1. Fix and verify `stop` shutdown.
   - Current implementation runs `wineboot.exe -k`, then `wineserver -k`.
   - Reproduce with running applications and identify remaining processes.
   - Compare survivors against prefix process matching and inspect their environment/parentage.
   - Keep `stop` graceful; use `kill` for brute-force cleanup.
   - Report remaining PIDs or a clear error if graceful shutdown cannot complete.
   - Add integration coverage for the shutdown behavior.

2. Complete `run` lifecycle integration.
   - Verify default executable, configured args, variants and CLI args end to end.
   - Verify Wine version mismatch upgrade before launch.
   - Persist state only after successful launch.

3. Complete `tricks` end to end.
   - Wire CLI command to configured winetricks executable.
   - Pass prefix runtime environment and supplied verbs.
   - Error clearly when winetricks is not configured.

4. Complete `info` end to end.
   - Resolve requested prefix and display useful config/layout/state details.

## P1: Process Tools and Verification

5. Improve process matching and `ps` output.
   - `ps` exists and selects by `WINEPREFIX` environment content.
   - Verify exact prefix matching to avoid substring collisions.
   - Define useful output when no PIDs match.

6. Add `kill --dry-run` / `-n`.
   - `kill` currently sends `SIGTERM` by default and `SIGKILL` with `-9`.
   - Dry-run should display targets without sending signals.
   - Reuse the process selection used by `ps`.

## P2: Prefix Lifecycle

7. Implement `new`.
   - Create modern layout.
   - Initialize prefix.
   - Set `WINEARCH` only during creation.

8. Implement `doctor`.
   - Check layout and broken symlinks.
   - Check missing Wine/winetricks and version mismatch.

9. Implement `migrate`.
   - Migrate legacy layout to modern layout.

## P3: Polish and Open Decisions

10. Make `wow64` a first-class architecture throughout config, validation, runtime, and docs.
11. Decide whether prefixes may omit explicit Wine references and define the default selection rule.
12. Confirm the `prefix.path` contract remains required in `RawConfig`.
13. Consider a structured warnings API for merge/validation.
14. Consider `cellar list --json` for integrations.
