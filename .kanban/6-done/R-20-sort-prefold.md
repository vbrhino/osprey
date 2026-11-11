---
id: R-20
title: Text sort folds case once per row
type: build
complexity: standard
depends_on: [R-04, R-15]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want sorting a million text rows to take under a second, so that local sort stays instant on big results.

## Scope

- `src/model/sort.rs`

## Out of scope

- other sort kinds

## Acceptance criteria

- [x] text keys are case-folded once per row before sorting (ASCII rows without allocation where possible, e.g. compare with `eq_ignore_ascii_case`-style byte folding; non-ASCII rows folded into an owned `String` once)
- [x] every existing `model::sort` test passes unchanged (order identical, stable, NULL placement)
- [x] a new test: non-ASCII case pairs (`Élan` / `élan` / `Zebra`) sort as before
- [x] `PERF_ONLY=sort_text_1m cargo run --release --example perf_core` before and after: report both medians; after ≤ 1000 ms

## Artifacts

- brief (= plan): `.kanban/briefs/R-20.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-20-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 11:15 kanban-flow: implement on local
- 2026-11-11 11:20 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 13:06 overseer: functional accept — sort_text_1m 343 → 122 ms → 6-done
