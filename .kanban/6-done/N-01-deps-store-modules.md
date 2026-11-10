---
id: N-01
title: Pin keyring, rusqlite, directories; create the new module files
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

As the developer, I want the new dependencies pinned and every new module file present, so that later cards only fill in one file each and never touch Cargo.toml or mod declarations.

## Scope

- `Cargo.toml`: add the three dependencies exactly as in the brief
- `src/lib.rs`: `pub mod store;`
- `src/sql/mod.rs`, `src/db/mod.rs`, `src/ui/mod.rs`, new `src/store/mod.rs`: declarations as in `architecture.md`
- new empty files (one `//!` line each): `sql/lex.rs`, `sql/readonly.rs`, `db/catalog.rs`, `store/db.rs`, `store/profiles.rs`, `store/secrets.rs`, `store/history.rs`, `store/favorites.rs`, `ui/profiles.rs`, `ui/explorer.rs`, `ui/history.rs`

## Out of scope

- any logic
- any change to existing module files beyond the `mod` lines

## Acceptance criteria

- [x] `cargo build` succeeds on macOS; `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` and `cargo test -q` are green
- [x] `Cargo.toml` `[dependencies]` gains exactly the three lines of the brief, nothing else changes
- [x] every file in the module tree of `architecture.md` exists and is declared

## Artifacts

- brief (= plan): `.kanban/briefs/N-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-01-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 07:56 kanban-flow: implement on local
- 2026-11-10 08:02 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
