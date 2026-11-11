---
id: R-04
title: Performance suite: core scenarios
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the owner, I want measured numbers for the data paths that scale with result size, so that performance work starts from a baseline and regressions show.

## Scope

- new `examples/perf_core.rs`

## Out of scope

- fixing any hot spot
- UI frame scenarios (R-07)
- asserts inside `cargo test`

## Acceptance criteria

- [x] scenarios, each with its budget: `ingest_1m` (1 000 000 × 10 through `Batcher` + `ResultSet::append`, as `examples/bench_ingest.rs`) ≤ 1000 ms; `sort_number_1m` ≤ 1000 ms; `sort_text_1m` (mixed case and non-ASCII words) ≤ 1000 ms; `export_csv_1m` (1 000 000 × 10 to a `Vec<u8>`) ≤ 1500 ms; `clone_set_1m` (`ResultSet::clone` of the 1M × 10 set — what sort, export and pin do on the UI thread today) ≤ 2 ms; `kv_shape_100k` (`kv::reply::shape` of a 100 000-element array reply) ≤ 100 ms
- [x] each scenario runs `PERF_RUNS` times (default 5; 3 for the 1M ones), prints one JSON line `{"scenario","n","median_ms","p95_ms","max_ms","budget_ms","over"}` to stdout and a table to stderr; `PERF_OUT=<file>` also appends the JSON lines there; `PERF_ONLY=<name>` runs one scenario
- [x] the program never fails on a budget (exit 0); it marks `over: true`
- [x] data is built deterministically (fixed seed, no new dependency); `cargo run --release --example perf_core` finishes in under 2 minutes on this machine (report the table in the card report)

## Artifacts

- brief (= plan): `.kanban/briefs/R-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-04-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 09:57 kanban-flow: implement on local
- 2026-11-11 10:16 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 11:11 overseer: functional accept — ran it: 6 scenarios, JSON + table, baseline in ~/Agent/ce/mssql-ui/perf/ → 6-done
