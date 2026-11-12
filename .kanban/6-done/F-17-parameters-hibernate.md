---
id: F-17
title: Query parameters and Paste with binds
type: build
complexity: standard
depends_on: [F-16]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a Java developer, I want to paste a Hibernate query with its binds and run it, so that debugging a JPA query takes seconds.

## Scope

- `?`, `:name`, undeclared `@name` prompt for values (remembered per query) and are sent as quoted literals
- `Paste with binds` turns `binding parameter [1] as [VARCHAR] - [x]` / p6spy logs into runnable SQL

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] `?` inside a string is not a parameter (tested with the lexer)
- [x] a Hibernate snippet with three binds becomes one runnable statement (tested)
- [x] NULL and dates typed correctly; the gate checks the final text

## Artifacts

- brief (= plan): `.kanban/briefs/F-17.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-17-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:47 kanban-flow: implement on sonnet
- 2026-11-12 10:55 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
