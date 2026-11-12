---
id: F-23
title: Schema compare between two connections
type: build
complexity: hard
depends_on: [F-22]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want to compare TST with ACC, so that I see which procs or columns differ before a release.

## Scope

- pick two connections/databases → objects only left, only right, different; click → text diff of definitions or column lists

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a proc changed on one side is listed with a line diff; whitespace-only differences can be ignored (tested on fixtures)
- [x] a column type change is shown
- [x] 5 000 objects compare in under 5 s after fetch

## Artifacts

- brief (= plan): `.kanban/briefs/F-23.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-23-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 09:24 kanban-flow: implement on sonnet
- 2026-11-12 09:38 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
