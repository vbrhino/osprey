---
id: F-13
title: Aggregates on a selection
type: build
complexity: mechanical
depends_on: [F-12]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer, I want count, sum and average of selected cells in the status bar, so that I check numbers without a query.

## Scope

- status bar: count, distinct, sum, avg, min, max of the selection

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] numeric cells give sum and avg; mixed cells give count only; NULLs excluded (tested)
- [ ] a 1 000 000-cell selection is computed off the UI thread or incrementally without stalling

## Artifacts

- brief (= plan): `.kanban/briefs/F-13.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-13-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:49 kanban-flow: implement on sonnet
- 2026-11-11 23:56 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
