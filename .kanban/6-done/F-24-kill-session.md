---
id: F-24
title: Kill session from Activity
type: build
complexity: standard
depends_on: [F-06]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a DBA, I want to end a runaway session from the activity view after a clear confirmation, so that I can unblock others.

## Scope

- Activity row → Kill: dialog with session, login, host, open transactions, statement; Confirm sends `KILL <id>` through the gate

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] refused on a read-only profile without the single-use override (tested)
- [x] never offered for the app's own session
- [x] a permission error is shown verbatim

## Artifacts

- brief (= plan): `.kanban/briefs/F-24.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-24-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:34 kanban-flow: implement on sonnet
- 2026-11-12 10:44 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-12 overseer: merge conflict; steered to merge build.
- 2026-11-12 11:10 kanban-flow: implement on sonnet
- 2026-11-12 11:12 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
