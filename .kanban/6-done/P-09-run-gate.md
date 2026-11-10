---
id: P-09
title: Run gate: override and confirm-before-write decisions
type: build
complexity: standard
depends_on: [P-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want one place that decides whether a run needs a confirmation, and a dialog that shows what I am confirming, so that writes on sensitive databases never happen by accident.

## Scope

- `src/ui/run_gate.rs`: `Gate`, `ConfirmKind`, `decide`, `ConfirmDialog`, tests

## Out of scope

- wiring (P-10)

## Acceptance criteria

- [x] read-only, override off → `Run { allow_write: false }` (the worker refuses writes itself)
- [x] read-only, override on → `Confirm { Override, reason }`; reason = the gate's text, or `no write detected` when `check_read_only` passes
- [x] not read-only, confirm on, `check_read_only` refuses → `Confirm { Write, reason }`; passes → `Run { allow_write: false }`
- [x] not read-only, confirm off → `Run { allow_write: false }`
- [x] the dialog shows the kind as title (`Run with writes allowed?` / `This script writes`), the database, the reason and the first 10 lines of the SQL; `Confirm` → `Some(true)`, `Cancel` or Esc → `Some(false)`

## Artifacts

- brief (= plan): `.kanban/briefs/P-09.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-09-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 10:20 kanban-flow: implement on local
- 2026-11-10 10:32 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — decide: 6/6 mutants killed (override, RO fall-through, confirm setting, RO inversion, kind, reason) → 6-done
