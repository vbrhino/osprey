---
id: F-16
title: Snippets
type: build
complexity: standard
depends_on: [F-15]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want `sel<Tab>` to expand to a template, so that common queries are two keystrokes.

## Scope

- abbreviation + Tab expands with tab stops; per-engine list; editable in settings; shown in completion

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] `sel<Tab>` inserts the template with the cursor on the first stop (tested)
- [x] a user snippet survives restart
- [x] no expansion inside a string or comment

## Artifacts

- brief (= plan): `.kanban/briefs/F-16.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-16-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:36 kanban-flow: implement on sonnet
- 2026-11-12 10:47 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
