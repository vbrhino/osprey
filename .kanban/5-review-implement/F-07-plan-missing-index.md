---
id: F-07
title: Plan view: missing-index hints
type: build
complexity: standard
depends_on: [S-10]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer, I want the plan to show its missing-index hint with ready DDL, so that I know the index the optimiser asked for.

## Scope

- `src/model/plan.rs` parses `MissingIndexes/MissingIndexGroup` (`@Impact`, `ColumnGroup @Usage`)
- `src/ui/plan_view.rs`: banner with impact and copyable `CREATE INDEX`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a plan with a hint shows banner and impact; one without shows none; several hints all listed
- [ ] the DDL lists equality, then inequality columns, then INCLUDE (tested on a fixture XML)
- [ ] copy only, never executes

## Artifacts

- brief (= plan): `.kanban/briefs/F-07.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-07-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:36 kanban-flow: implement on sonnet
- 2026-11-11 23:39 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
