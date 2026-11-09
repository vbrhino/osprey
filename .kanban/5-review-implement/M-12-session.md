---
id: M-12
title: Session: pure UI state reducer for worker events
type: build
complexity: standard
depends_on: [M-06]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As the app, I want all event handling in a pure reducer, so that the UI logic is tested without a window and stale events of an earlier query can never corrupt the current results.

## Scope

- `src/ui/session.rs`: `Status`, `Session`, tests

## Out of scope

- egui code
- column widths (the app caches those)

## Acceptance criteria

- [ ] `start_query` increments `query_id`, clears `sets`, sets `Running { rows: 0 }` and returns the new id
- [ ] events whose `query_id` is not the current one change nothing
- [ ] `ResultStarted` creates the set at `set_index`; `Rows` appends to that set and adds to `Running.rows`
- [ ] `QueryDone` → `Done { rows, elapsed }`; `QueryFailed` → `Failed(message)` and keeps the rows already received
- [ ] `Connected` sets `server` and clears `connect_error`; `ConnectFailed` sets `connect_error`; `Disconnected` clears `server` and, if a query was running, sets `Failed("disconnected")`
- [ ] an `append` `CapacityError` sets `Failed("result too large")`

## Artifacts

- brief (= plan): `.kanban/briefs/M-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-12-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:49 kanban-flow: implement on local
- 2026-11-09 21:56 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
