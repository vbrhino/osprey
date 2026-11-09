---
id: M-08
title: DB worker: stream query results in chunks
type: build
complexity: hard
depends_on: [M-07, M-02, M-04]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want results to stream in while the query runs, batch by batch and result set by result set, so that the first rows of a huge query show up at once.

## Scope

- the `execute` function in `src/db/worker.rs`
- `tests/live.rs` with `#[ignore]` live-server tests

## Out of scope

- cancel
- PRINT/info messages
- rows-affected counts
- any change to the command loop beyond calling `execute`

## Acceptance criteria

- [x] each batch from `split_batches` runs via `simple_query`; a `Metadata` item starts a new set: pending rows of the previous set are flushed first, then `ResultStarted { set_index }` (0, 1, … across all batches)
- [x] rows are written with `write_cell` into the `Batcher` (2 000 rows / 50 ms) and sent as `Rows`; the rest is flushed at the end of each set
- [x] `QueryDone { total_rows, elapsed }` after the last batch; an error stops the remaining batches and sends `QueryFailed` with the server message; `CapacityError` → `QueryFailed { message: "result too large" }`
- [x] `ColumnMeta.type_name` is `format!("{:?}", column.column_type())`
- [x] `tests/live.rs` (ignored, needs `MSSQL_TEST_PASSWORD`, sa@localhost:1433, trust_cert): two result sets in one batch; 100 000 rows arrive in more than one `Rows` chunk; a NULL reads `None`; an error in batch 2 of 3 yields `QueryFailed` and no `QueryDone`

## Artifacts

- brief (= plan): `.kanban/briefs/M-08.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-08-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:56 kanban-flow: implement on local
- 2026-11-09 22:10 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-09 22:12 overseer: functional accept — 6 live tests green against SQL Server 2022 container (127.0.0.1:14330, port patched locally). Follow-up M-15: live tests must not default to 1433 (on this Mac that is a tunnel to a client server) → 6-done
