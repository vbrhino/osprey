---
id: P-22
title: Store: saved editor tabs
type: build
complexity: mechanical
depends_on: [P-02]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want my editor tabs back after a restart, so that work in progress survives closing the app.

## Scope

- `src/store/tabs.rs`: `SavedTab`, `tabs`, `save_tabs`, tests

## Out of scope

- tabs UI (P-23)

## Acceptance criteria

- [x] `save_tabs` replaces all rows in one transaction, positions 0..n
- [x] `tabs()` returns them by position
- [x] saving an empty list clears them

## Artifacts

- brief (= plan): `.kanban/briefs/P-22.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-22-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 13:41 kanban-flow: implement on local
- 2026-11-10 13:54 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — leaf module; ACs covered by its unit tests (431 green on build); visible behaviour re-checked with the app wiring cards → 6-done
