---
id: F-14
title: Filter any result locally (Ctrl+F)
type: build
complexity: standard
depends_on: [F-13]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer, I want to filter rows of any result, so that I find the row I need in a big result.

## Scope

- Ctrl+F on a grid → filter box; non-matching rows hidden via a row index like the local sort, computed on a thread; `312 of 1 204 000`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] 1 000 000 rows filter in under 1 s release (perf scenario)
- [ ] clearing restores order and sort; copy and export follow the filter (tested)
- [ ] case-insensitive by default

## Artifacts

- brief (= plan): `.kanban/briefs/F-14.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-14-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:56 kanban-flow: implement on sonnet
- 2026-11-12 00:09 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
