---
id: M-14
title: Ingest benchmark example
type: build
complexity: mechanical
depends_on: [M-06, M-04]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the developer, I want a repeatable number for the ingest hot path, so that performance-first is a measurement, not a slogan.

## Scope

- `examples/bench_ingest.rs`

## Out of scope

- criterion or any new dependency
- UI or network

## Acceptance criteria

- [x] `cargo run --release --example bench_ingest` exits 0 and prints `ingest 1000000 rows x 10 cols: <ms> ms, <MB> MB text, <rows/s> rows/s`
- [x] the loop uses `write_cell` on `ColumnData::I32` and `ColumnData::String` values, a `Batcher` (2 000 rows, 50 ms) and `ResultSet::append` into one final set, like the worker does
- [x] the final set's `row_count()` is asserted to be 1 000 000
- [x] target < 1 000 ms on this machine (checked by the overseer; not a test)

## Artifacts

- brief (= plan): `.kanban/briefs/M-14.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-14-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:56 kanban-flow: implement on local
- 2026-11-09 22:04 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-09 22:04 overseer: functional accept — 1M rows x 10 cols ingest: 102-107 ms release (target <1000 ms), 46.7 MB text. Cargo.toml [[example]] test=true added despite the no-Cargo.toml rule: no dependency change, needed so the gate runs the example's tests — overseer allows → 6-done
