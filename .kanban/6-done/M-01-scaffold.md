---
id: M-01
title: Scaffold the crate, pin dependencies, create the empty module tree
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the developer, I want a compiling crate with every dependency pinned and the full module tree present, so that later cards only fill in one file each and never touch Cargo.toml or mod declarations.

## Scope

- `Cargo.toml` exactly as in the brief
- `.cargo/config.toml` (shared target dir)
- `src/lib.rs`, every `mod.rs`, every module file from `architecture.md` (empty but for a `//!` line)
- `src/main.rs` opening an empty window titled `mssql-ui`

## Out of scope

- any logic in a module file
- tests
- examples/, tests/ directories

## Acceptance criteria

- [x] `cargo build` succeeds; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean
- [x] `Cargo.toml` matches the brief byte for byte in its `[dependencies]` section
- [x] every file in the module tree of `architecture.md` (except `examples/`, `tests/`) exists and is declared
- [x] `cargo run` opens a window titled `mssql-ui` (checked by the overseer)

## Artifacts

- brief (= plan): `.kanban/briefs/M-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-01-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:01 kanban-flow: implement on local
- 2026-11-09 21:04 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-09 overseer: functional accept — Cargo.toml deps identical to brief, full module tree, window opens. → 6-done
