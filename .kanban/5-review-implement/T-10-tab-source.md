---
id: T-10
title: TabSource
type: build
complexity: standard
depends_on: [S-04, T-05]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As the developer, I want a tab to say what it shows in one field, so that a tab cannot be two kinds at once.

## Scope

- `enum TabSource { Free, Table(TableQuery), Key(String), Index(IndexQuery) }`; `Tab.source` replaces three fields; accessors `table()`, `table_mut()`, `key()`, `index()`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] no `.table`, `.key` or `.index` field on `Tab`
- [ ] opening the same table, key or index twice still focuses the existing tab (existing tests)

## Artifacts

- brief (= plan): `.kanban/briefs/T-10.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-10-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 09:30 kanban-flow: implement on sonnet
- 2026-11-12 09:35 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
