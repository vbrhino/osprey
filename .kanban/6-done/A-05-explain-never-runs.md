---
id: A-05
title: Estimated Explain never runs a script
type: build
complexity: standard
depends_on: [A-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want Explain to show a plan and nothing else, also on a writable connection, so that a script cannot execute behind Explain.

## Scope

- `check_estimated_script` applies on every connection, not only guarded ones

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] test: on a writable connection, estimated Explain of `SET SHOWPLAN_XML OFF` + `GO` + `SELECT @@SPID` is refused and nothing runs
- [x] UAT: the same on a prod profile shows the refusal

## Artifacts

- brief (= plan): `.kanban/briefs/A-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-05-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:07 kanban-flow: implement on sonnet
- 2026-11-11 23:11 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
