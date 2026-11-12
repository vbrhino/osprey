---
id: F-07
title: Plan view: missing-index hints
type: build
complexity: standard
depends_on: [S-10]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want the plan to show its missing-index hint with ready DDL, so that I know the index the optimiser asked for.

## Scope

- `src/model/plan.rs` parses `MissingIndexes/MissingIndexGroup` (`@Impact`, `ColumnGroup @Usage`)
- `src/ui/plan_view.rs`: banner with impact and copyable `CREATE INDEX`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a plan with a hint shows banner and impact; one without shows none; several hints all listed
- [x] the DDL lists equality, then inequality columns, then INCLUDE (tested on a fixture XML)
- [x] copy only, never executes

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
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
