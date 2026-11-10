---
id: P-01
title: Pin serde_json, rfd, roxmltree; create the new module files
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

As the developer, I want the new dependencies pinned and every new module file present, so that later cards fill one file each.

## Scope

- `Cargo.toml`: the three lines of the brief
- `src/lib.rs`: `pub mod ai;`
- `src/model/mod.rs`, `src/store/mod.rs`, `src/ui/mod.rs`, new `src/ai/mod.rs`: declarations as in `architecture.md`
- new files with one `//!` line each: `store/settings.rs`, `store/tabs.rs`, `store/ai.rs`, `model/export.rs`, `model/plan.rs`, `ai/context.rs`, `ai/tasks.rs`, `ai/runner.rs`, `ui/run_gate.rs`, `ui/cell_view.rs`, `ui/complete.rs`, `ui/palette.rs`, `ui/plan_view.rs`, `ui/tabs.rs`, `ui/ai_panel.rs`, `ui/settings.rs`

## Out of scope

- any logic

## Acceptance criteria

- [x] `cargo build`, clippy, fmt and `cargo test -q` are green
- [x] `[dependencies]` gains exactly the three lines of the brief
- [x] every file of the module tree in `architecture.md` exists and is declared

## Artifacts

- brief (= plan): `.kanban/briefs/P-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-01-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 10:09 kanban-flow: implement on local
- 2026-11-10 10:11 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — build green, deps and modules present → 6-done
