---
id: A-13
title: Messages: PRINT, rows affected, every error
type: build
complexity: standard
depends_on: [A-11, T-13]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer, I want PRINT output and row counts, so that I see what a script did.

## Scope

- worker collects info messages and per-statement row counts per query; a Messages tab next to the results
- all errors of a batch, not only the first

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `PRINT 'hello'; SELECT 1` shows `hello` in Messages
- [ ] live: an UPDATE under the override shows `n rows affected`
- [ ] two errors in one batch both show

## Artifacts

- brief (= plan): `.kanban/briefs/A-13.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-13-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:23 kanban-flow: implement on sonnet
- 2026-11-11 23:28 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-12 overseer: block accepted (tiberius drops info/done/extra errors); depends on T-13 (vendored patch); back to implement.
- 2026-11-12 10:23 kanban-flow: implement on sonnet
- 2026-11-12 10:24 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-12 overseer: T-13 landed; signatures added to architecture (Messages); steered to merge build.
- 2026-11-12 10:34 kanban-flow: implement on sonnet
- 2026-11-12 10:40 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-12 overseer: merge conflict; steered to merge build.
- 2026-11-12 11:10 kanban-flow: implement on sonnet
- 2026-11-12 11:14 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
