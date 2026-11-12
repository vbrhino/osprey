---
id: A-21
title: Cancel works everywhere
type: build
complexity: standard
depends_on: [A-13]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user, I want Cancel to stop anything that waits on the server, so that a half-open connection never hangs the app.

## Scope

- every await on the SQL client goes through the cancellable wait; tree and catalog requests can be cancelled

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live with a half-open proxy: Cancel returns within 1 s
- [ ] a tree request can be cancelled (test)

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
