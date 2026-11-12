---
id: F-08
title: Plan view: warning badges and estimate skew
type: build
complexity: standard
depends_on: [F-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want warnings and bad estimates marked on the plan, so that the cause of a slow query stands out.

## Scope

- warnings `PlanAffectingConvert`, `SpillToTempDb`, `NoJoinPredicate`, `ColumnsWithNoStatistics`, `MemoryGrantWarning` per operator; skew `RunTimeInformation @ActualRows` vs `@EstimateRows` ≥ 10× on actual plans

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a fixture plan for `WHERE varchar_col = N'x'` shows the conversion warning; a list panel names each warning and selects its operator on click
- [x] skew is flagged only on actual plans
- [x] live: an actual plan on 14330 with an implicit conversion shows the badge

## Artifacts

- brief (= plan): `.kanban/briefs/F-08.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-08-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:39 kanban-flow: implement on sonnet
- 2026-11-11 23:49 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
