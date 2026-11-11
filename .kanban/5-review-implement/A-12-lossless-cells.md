---
id: A-12
title: Lossless cell text
type: build
complexity: standard
depends_on: []
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user who exports money and binary data, I want exact values, so that exports are correct.

## Scope

- money/smallmoney rendered from the wire integer with 4 decimals
- binary kept in full in the model (the grid truncates for display only)
- floats with shortest round-trip, exponent for very large/small

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: `922337203685477.5807` money renders exactly
- [ ] test: a 3 000-byte varbinary exports in full
- [ ] test: `1e300` renders as `1e300`

## Artifacts

- brief (= plan): `.kanban/briefs/A-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-12-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:48 kanban-flow: implement on sonnet
- 2026-11-11 22:50 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
