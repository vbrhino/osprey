---
id: P-05
title: Worker: single-use override and query cancel
type: build
complexity: hard
depends_on: [P-04]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to run one script past the read-only gate when I explicitly allow it, and to cancel a query that runs too long, so that read-only stays the default without blocking me and a bad query never holds the app.

## Scope

- `src/db/worker.rs`: `allow_write`, cancel, tests
- `tests/live.rs`: live tests

## Out of scope

- UI (P-10)

## Acceptance criteria

- [x] `Execute { allow_write: true }` on a read-only connection skips the gate and the backstop transaction for that command only; the next `Execute` without it is gated again (live: `SELECT 1 AS x INTO #t` succeeds with it, fails without it)
- [x] `allow_write` on a connection that is not read-only changes nothing
- [x] the cancel flag is cleared at the start of each `Execute`
- [x] while a query streams or waits for its first row, a set flag is seen within ~100 ms: the stream and client are dropped, the worker reconnects with the kept config, re-runs `USE` of the database it was in, sends `QueryFailed { message: "cancelled" }`, then `ContextChanged` if the key differs from before (live: `WAITFOR DELAY '00:00:30'; SELECT 1` on a non-read-only connection is cancelled in < 2 s and a following `SELECT DB_NAME()` runs in the same database)
- [x] a failed reconnect after cancel sends `QueryFailed("cancelled")` then `Disconnected`
- [x] rows already sent before the cancel stay sent (the UI keeps them)

## Artifacts

- brief (= plan): `.kanban/briefs/P-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-05-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 10:39 kanban-flow: implement on local
- 2026-11-10 11:11 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (test-coverage)
- 2026-11-10 12:00 overseer: back to 4-implement; open findings appended to the brief (flow restarted on the new review matrix)
- 2026-11-10 12:07 kanban-flow: implement on local
- 2026-11-10 12:10 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — live: override, cancel, reconnect-context tests pass on 14330 (39/43, failures are P-06/P-08) → 6-done
