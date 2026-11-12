---
id: T-12
title: Result sets shared, not cloned
type: build
complexity: standard
depends_on: [T-11]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user with very large results, I want sort, export and pin to share the set, so that a 2 GiB set is never copied on the UI thread.

## Scope

- `sets: Vec<Arc<ResultSet>>`, `pinned: Vec<(String, Arc<ResultSet>)>`; `set_at` via `Arc::make_mut`; sort, export, pin use `Arc::clone`; test helpers return `Arc<ResultSet>`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] no `ResultSet` `.clone()`/`.cloned()` in `src/ui` outside tests
- [ ] `clone_set_1m` measures the share and reads < 0.01 ms
- [ ] rows arriving during an export leave the file at the row count it started with (tested)

## Artifacts

- brief (= plan): `.kanban/briefs/T-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-12-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:13 kanban-flow: implement on sonnet
- 2026-11-12 10:20 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
