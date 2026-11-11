---
id: F-09
title: Open and save .sqlplan files
type: build
complexity: mechanical
depends_on: [F-08]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer, I want to save a plan and open one a DBA mailed me, so that plans travel like in SSMS.

## Scope

- Save on any plan; File → Open / drop a `.sqlplan` opens the plan view without a connection

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a saved file is the XML as received
- [ ] opening needs no connection; malformed XML shows a message, no panic (tested)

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
