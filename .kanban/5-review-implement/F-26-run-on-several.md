---
id: F-26
title: Run one script on several connections
type: build
complexity: standard
depends_on: [F-24]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer, I want to run the same check on TST, ACC and PRD at once, so that comparing environments is one action.

## Scope

- `Run on…` → tick profiles → one result tab per connection with its colour pill; optional merged grid with a `connection` column

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] each connection's own gate and confirm rules apply; a refused write on one does not stop the others (tested with fakes)
- [ ] one failure shows only in its tab; cancel stops all

## Artifacts

- brief (= plan): `.kanban/briefs/F-26.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-26-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 11:12 kanban-flow: implement on sonnet
- 2026-11-12 11:20 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
