# AGENTS.md

## Project State

- `PLAN.md` is source of truth for roadmap.
- Current implemented core: config load/merge/validate and prefix layout detection.
- Current CLI surface in `src/main.rs`: `run`, `shell`, `stop`, `tricks`, `info`, `list`.
- Planned additions: `ps`, `kill`, `new`, `doctor`, `migrate`, runtime env builder, state handling, `wow64` support.

## Working Rules

- Read `PLAN.md` before changing roadmap or implementation order.
- Keep edits small and local.
- Do not revert unrelated work.
- Use `apply_patch` for manual file edits.
- Prefer ASCII unless file already uses non-ASCII.

## Verification

- Run `cargo check` after code changes.
- Run `cargo test` when tests exist or behavior changes.
- Run `cargo fmt --check` before finishing if formatting may have changed.

## Conventions

- `stop` means normal prefix shutdown.
- `kill` means brute-force cleanup for broken sessions.
- `ps` matches processes for a chosen prefix via env.
- `wow64`, `win32`, `win64` are valid Wine architecture values.
