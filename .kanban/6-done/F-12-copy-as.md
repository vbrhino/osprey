---
id: F-12
title: Copy selection as IN-list, INSERT, Markdown, JSON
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

As a developer, I want to copy cells straight into a query or a ticket, so that I stop hand-editing quotes.

## Scope

- grid selection menu `Copy as` → `IN (...)`, INSERT statements, Markdown table, JSON

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] NULLs become `NULL`, quotes doubled, numeric columns unquoted (tested)
- [x] column order follows the grid; 100 000 cells copy without a UI stall

## Artifacts

- brief (= plan): `.kanban/briefs/F-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-12-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:41 kanban-flow: implement on sonnet
- 2026-11-11 23:48 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
