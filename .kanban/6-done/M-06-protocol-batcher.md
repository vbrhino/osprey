---
id: M-06
title: DB thread protocol and the row Batcher
type: build
complexity: standard
depends_on: [M-03, M-05]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the DB thread, I want to ship rows to the UI in chunks bounded by size and age, so that the first rows show up fast and a million rows do not flood the channel.

## Scope

- `src/db/protocol.rs`: `Command`, `Event`, `Batcher`, tests for `Batcher`

## Out of scope

- the thread itself (M-07)
- tests of the enums

## Acceptance criteria

- [x] `row_done` returns `None` until `max_rows` complete rows, then `Some` chunk with exactly `max_rows` rows; the next chunk starts empty
- [x] with `max_age` elapsed since the chunk's first row, `row_done` returns the chunk even if it holds 1 row
- [x] the age clock starts at the first row of each new chunk, not at the previous flush
- [x] `flush` returns the remaining rows, or `None` when the current chunk is empty
- [x] each chunk carries the batcher's columns

## Artifacts

- brief (= plan): `.kanban/briefs/M-06.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-06-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:31 kanban-flow: implement on local
- 2026-11-09 21:40 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-09 21:41 overseer: functional accept — Batcher per spec, injected clock, all ACs tested → 6-done
