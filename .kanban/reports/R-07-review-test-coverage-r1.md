# R-07 review — test-coverage (round 1)

Findings:

- examples/perf_frames.rs:368 (tests module) / Cargo.toml:28-31 — the 7 tests never run under `cargo test`: examples default to `test = false` and only `bench_ingest` is opted in (the Cargo.toml comment says so itself). `cargo test -q` shows none of them; only `cargo test --example perf_frames` runs them (7 pass). Every guard (scroll check, expand sequence, p95 rank, JSON keys, `over` rule) is dead in the normal test run, so a regression in them goes unseen. Fix: add `[[example]] name = "perf_frames" test = true`. (Same gap exists for `perf_core`; out of this card's scope, worth noting.)
- examples/perf_frames.rs:~100-108 (PERF_ONLY / PERF_RUNS / PERF_OUT handling in `main`) — no test for unknown `PERF_ONLY` error, non-positive/garbage `PERF_RUNS` error, or `PERF_OUT` append. AC requires behaviour "exactly as perf_core"; perf_core has no such tests either, so low severity. A small pure helper for env parsing would be testable; optional.
- examples/perf_frames.rs: `the_wide_grid_scenario_scrolls_down` and siblings assert only `timings.len()`; the real guard is the scenario's `Err` on a missing on-screen marker. That does catch the intended bugs (no scroll, tree not expanded), so acceptable. Not tested: the negative path (scenario returns `Err` when the precondition fails). Optional.
- Scenario parameters (100 000 × 200, 50 × 4 × 1 MB, 10 000 keys/tables, budgets 8/16/4/4 ms, frame counts 60/30/30/30) are not asserted anywhere; a typo in `SCENARIOS` or the constants would pass all tests. Cheap fix: one test pinning name/n/frames/budget per scenario (n and columns for the grids). Low severity, but this is the card's core acceptance data.
- Wall-time AC (< 2 min) is not testable in `cargo test`; verified only by running the example — outside this facet.

VERDICT: rework

KANBAN-DONE R-07
