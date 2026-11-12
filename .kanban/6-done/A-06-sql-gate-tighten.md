---
id: A-06
title: Tighten the SQL read-only gate
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of a read-only connection, I want loops, waits and escapes refused too, so that read-only cannot block or misuse a shared server.

## Scope

- `src/sql/readonly.rs`: deny list and EXEC name rule

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] refused with a test each: `WAITFOR`, `WHILE`, `GOTO`, `RAISERROR`, `THROW`, `ADD SIGNATURE`, `OPEN`, `REVERT`, `REPEATABLEREAD`, `READCOMMITTEDLOCK`, `QUERYTRACEON`, `EXEC sp_help.evil_proc`, `EXEC sp_tables.dbo.evil`, `SET DEADLOCK_PRIORITY HIGH`
- [x] every existing allowed case still passes; bundled diagnostic scripts (if present) still pass

## Artifacts

- brief (= plan): `.kanban/briefs/A-06.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-06-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:40 kanban-flow: implement on sonnet
- 2026-11-11 22:43 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
