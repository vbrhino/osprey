---
id: A-21
title: Cancel works everywhere
type: build
complexity: standard
depends_on: [A-13]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want Cancel to stop anything that waits on the server, so that a half-open connection never hangs the app.

## Scope

- every await on the SQL client goes through the cancellable wait; tree and catalog requests can be cancelled

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] live with a half-open proxy: Cancel returns within 1 s
- [x] a tree request can be cancelled (test)

## Artifacts

- brief (= plan): `.kanban/briefs/A-21.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-21-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 11:14 kanban-flow: implement on sonnet
- 2026-11-12 11:27 kanban-flow: facets accept after 3 round(s) on opus; merged; functional review: overseer
- 2026-11-12 11:43 overseer: functional accept — final verification 2026-11-12: 1441 unit, live SQL 99 / Redis 30 / ES 13, UAT 13, perf all within budget (editor_type_50k 79 → 3,1 ms); A-13 needed a flush-order follow-up → 6-done
