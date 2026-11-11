---
id: R-07
title: Performance suite: UI frame scenarios
type: build
complexity: standard
tier: sonnet
depends_on: [R-02]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the owner, I want frame times of the heavy widgets measured, so that the UI stays smooth on big data and regressions show.

## Scope

- new `examples/perf_frames.rs`

## Out of scope

- fixing any hot spot
- asserts inside `cargo test`

## Acceptance criteria

- [x] scenarios and budgets (per frame): `grid_wide_scroll` (100 000 rows × 200 short columns, 60 frames scrolling down) p95 ≤ 8 ms; `grid_big_cells` (50 rows × 4 columns of 1 MB text each, 30 frames) p95 ≤ 16 ms; `key_tree_10k` (`KeyTree` with 10 000 keys under the root, expanded, 30 frames) p95 ≤ 4 ms; `explorer_10k` (an `Explorer` schema with 10 000 tables expanded, 30 frames) p95 ≤ 4 ms
- [x] frames are run with `egui_kittest::Harness::new_ui` (no GPU rendering), timing each `harness.step()`; output format, `PERF_OUT`, `PERF_ONLY` and exit-0 behaviour exactly as `examples/perf_core.rs` (R-04) — if R-04 is not merged yet, use the format from `.kanban/briefs/R-04.md`
- [x] `cargo run --release --example perf_frames` finishes in under 2 minutes; report the table

## Artifacts

- brief (= plan): `.kanban/briefs/R-07.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-07-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 overseer: tier pinned to sonnet (owner: Claude takes what the local model is not expected to do).
- 2026-11-11 10:16 kanban-flow: implement on sonnet
- 2026-11-11 10:32 kanban-flow: STOPPED for the overseer: rework round 3 ended without a report
- 2026-11-11 overseer: merged by hand (test-coverage finding was out of card scope: overseer added [[example]] test = true for perf_core and perf_frames); build green.
- 2026-11-11 11:11 overseer: functional accept — ran it: 4 frame scenarios, all over budget → R-21..R-23 → 6-done
