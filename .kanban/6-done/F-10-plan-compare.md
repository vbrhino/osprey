---
id: F-10
title: Plan compare
type: build
complexity: standard
depends_on: [F-09]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want two plans side by side with their differences, so that I see why a query changed.

## Scope

- pick two plans (tabs or files) → side by side, differing operators highlighted, a property table (cost, rows, memory grant, DOP, CE version)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] identical plans report "no differences"; a seek versus a scan on the same table is highlighted (fixtures)
- [x] a file compares with a live plan

## Artifacts

- brief (= plan): `.kanban/briefs/F-10.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-10-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:57 kanban-flow: implement on sonnet
- 2026-11-12 00:06 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
