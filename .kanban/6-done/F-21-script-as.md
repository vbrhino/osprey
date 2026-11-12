---
id: F-21
title: Script as CREATE / SELECT / INSERT / UPDATE / EXEC
type: build
complexity: standard
depends_on: [F-20]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want templates for an object, so that I write DML and EXEC calls without looking up columns.

## Scope

- explorer menu → Script as CREATE / SELECT / INSERT / UPDATE / DELETE template / EXEC into a new tab

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] table DDL recreates PK, defaults and FKs on an empty database (live test)
- [x] identity and computed columns left out of INSERT
- [x] EXEC lists every parameter with its type as a comment

## Artifacts

- brief (= plan): `.kanban/briefs/F-21.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-21-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:35 kanban-flow: implement on sonnet
- 2026-11-12 00:41 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-12 overseer: back to implement after the night run stopped (weekly usage limit at ~01:00 made workers end without a report).
- 2026-11-12 09:02 kanban-flow: implement on sonnet
- 2026-11-12 09:15 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
