---
id: T-02
title: Completion matches a big catalog without allocating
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

As a user with a 20 000-object catalog, I want completion to answer in about a millisecond, so that typing never stutters.

## Scope

- `src/ui/complete.rs`: `object_class` without `format!`, `fold` with an ASCII fast path, early stop at `limit`
- `examples/perf_core.rs`: scenario `complete_20k`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] `complete_20k` (20 000 objects × 12 columns, tails `SEL`, `FROM obj`, `o.col`) p95 ≤ 1.5 ms (today ~5–6 ms)
- [x] existing completion tests pass unchanged
- [x] no `format!` or `to_lowercase` in the per-object path

## Artifacts

- brief (= plan): `.kanban/briefs/T-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-02-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:41 kanban-flow: implement on sonnet
- 2026-11-12 00:46 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-12 overseer: back to implement after the night run stopped (weekly usage limit at ~01:00 made workers end without a report).
- 2026-11-12 09:09 kanban-flow: implement on sonnet
- 2026-11-12 09:17 kanban-flow: facets accept after 3 round(s) on opus; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
