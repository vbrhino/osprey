---
id: F-09
title: Open and save .sqlplan files
type: build
complexity: mechanical
depends_on: [F-08]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want to save a plan and open one a DBA mailed me, so that plans travel like in SSMS.

## Scope

- Save on any plan; File → Open / drop a `.sqlplan` opens the plan view without a connection

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a saved file is the XML as received
- [x] opening needs no connection; malformed XML shows a message, no panic (tested)

## Artifacts

- brief (= plan): `.kanban/briefs/F-09.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-09-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:49 kanban-flow: implement on sonnet
- 2026-11-11 23:57 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
