---
id: A-19
title: Export fidelity options
type: build
complexity: standard
depends_on: [A-12]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user exporting to Excel or SQL, I want NULLs, encodings and types right, so that exports open correctly.

## Scope

- CSV: NULL token option and UTF-8 BOM option; optional `'` prefix for cells starting `= + - @`; INSERT and JSON typed by `type_name` (numbers unquoted, binary as `0x…`)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] tests per option
- [x] existing export tests pass

## Artifacts

- brief (= plan): `.kanban/briefs/A-19.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-19-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 09:05 kanban-flow: implement on sonnet
- 2026-11-12 09:10 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
