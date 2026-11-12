---
id: V-01
title: Row limit: the SQL worker pauses at the allowance
type: build
complexity: hard
tier: opus
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who runs SELECT * on a huge table, I want the app to stop reading at 100 000 rows and wait, so that memory stays sane and I decide whether to load more.

## Scope

- `src/db/worker.rs`: a shared `allowance: Arc<AtomicU64>` on the handle; the read loop stops reading when rows reach it and waits (cancellable) until the allowance grows or cancel is raised
- `Event::Paused { query_id: u64, rows: u64 }` in `src/db/protocol.rs`; one ignore arm in the app until V-02

## Out of scope

- UI (V-02)
- count (V-03)

## Acceptance criteria

- [x] live: with allowance 1000, a 50 000-row SELECT sends 1000 rows and `Paused { rows: 1000 }`, then nothing; raising the allowance to 2000 resumes and pauses at 2000; lifting it finishes with `QueryDone` and 50 000 rows in total
- [x] live: cancel while paused ends the query with the rows kept (`QueryFailed`/cancel status as today) and the connection runs the next query
- [x] rows already batched are flushed before `Paused`; the pause does not block the worker's other channels beyond this query

## Artifacts

- brief (= plan): `.kanban/briefs/V-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/V-01-*.md`

## Log

- 2026-11-12 `1-requirement` — from the owner's decisions of 2026-11-12 (row limit 100 000 with load more / load all after a count; keep the tiberius patch maintainable).
- 2026-11-12 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-12 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 15:56 kanban-flow: implement on opus
- 2026-11-12 16:07 kanban-flow: facets accept after 2 round(s) on opus; merged; functional review: overseer
- 2026-11-12 16:21 overseer: functional accept — verified 2026-11-12 16:20: 1457 unit, live SQL 105 (pause, load more, count) / Redis 30 / ES 13, UAT 13 → 6-done
