---
id: M-07
title: DB worker thread: connect, disconnect, shutdown
type: build
complexity: hard
depends_on: [M-06]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As the UI, I want a background thread that owns the SQL Server connection and talks to me only via channels, so that connecting never freezes the window.

## Scope

- `src/db/worker.rs`: `WorkerHandle`, `spawn`, the command loop, connect/disconnect/shutdown, a stub `execute`

## Out of scope

- running queries (M-08: leave `execute` as a stub that sends `QueryFailed { message: "execute: not implemented" }`)
- cancel, reconnect, pooling

## Acceptance criteria

- [ ] `Connect` to a closed port (127.0.0.1:1) yields `ConnectFailed` within 5 s
- [ ] `Execute` while not connected yields `QueryFailed` with the same `query_id` and message `not connected`
- [ ] `notify` is called once after every event sent
- [ ] `Shutdown`, or dropping the `commands` sender, ends the thread: `events.recv()` then returns `Err`
- [ ] on connect success the thread sends `Connected { server }` with the first line of `SELECT @@VERSION` (checked live by the overseer)
- [ ] connect has a 10 s timeout → `ConnectFailed { message: "connect timeout" }`

## Artifacts

- brief (= plan): `.kanban/briefs/M-07.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-07-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:40 kanban-flow: implement on local
- 2026-11-09 21:49 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
