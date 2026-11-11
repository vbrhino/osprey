---
id: A-02
title: SQL: no hidden 30 s timeout; a poisoned client is dropped
type: build
complexity: standard
tier: opus
depends_on: [S-06]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer running a long report query, I want it to run until it ends or I cancel, so that a 40-second query does not break my connection.

## Scope

- `Config::command_timeout` owned by the app (none by default; cancel is the way out)
- after a driver error that poisons the client, the worker drops the socket and reports `Disconnected`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `SELECT 1 WAITFOR DELAY '00:00:40' SELECT 2` (writable profile) returns both rows
- [ ] live: after a forced protocol error the next run reconnects or says the connection was lost; never `left out of sync` forever

## Artifacts

- brief (= plan): `.kanban/briefs/A-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-02-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:28 kanban-flow: implement on opus
- 2026-11-11 22:40 kanban-flow: facets accept after 2 round(s) on opus; merged; functional review: overseer
