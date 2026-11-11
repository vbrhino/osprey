# Review brief R-07 — facet: test-coverage

You review ONE facet of card R-07. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want frame times of the heavy widgets measured, so that the UI stays smooth on big data and regressions show.

## Scope

- new `examples/perf_frames.rs`

## Out of scope

- fixing any hot spot
- asserts inside `cargo test`

## Acceptance criteria

- [ ] scenarios and budgets (per frame): `grid_wide_scroll` (100 000 rows × 200 short columns, 60 frames scrolling down) p95 ≤ 8 ms; `grid_big_cells` (50 rows × 4 columns of 1 MB text each, 30 frames) p95 ≤ 16 ms; `key_tree_10k` (`KeyTree` with 10 000 keys under the root, expanded, 30 frames) p95 ≤ 4 ms; `explorer_10k` (an `Explorer` schema with 10 000 tables expanded, 30 frames) p95 ≤ 4 ms
- [ ] frames are run with `egui_kittest::Harness::new_ui` (no GPU rendering), timing each `harness.step()`; output format, `PERF_OUT`, `PERF_ONLY` and exit-0 behaviour exactly as `examples/perf_core.rs` (R-04) — if R-04 is not merged yet, use the format from `.kanban/briefs/R-04.md`
- [ ] `cargo run --release --example perf_frames` finishes in under 2 minutes; report the table


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# R-07 review — test-coverage (round 1)

Findings:

- examples/perf_frames.rs:368 (tests module) / Cargo.toml:28-31 — the 7 tests never run under `cargo test`: examples default to `test = false` and only `bench_ingest` is opted in (the Cargo.toml comment says so itself). `cargo test -q` shows none of them; only `cargo test --example perf_frames` runs them (7 pass). Every guard (scroll check, expand sequence, p95 rank, JSON keys, `over` rule) is dead in the normal test run, so a regression in them goes unseen. Fix: add `[[example]] name = "perf_frames" test = true`. (Same gap exists for `perf_core`; out of this card's scope, worth noting.)
- examples/perf_frames.rs:~100-108 (PERF_ONLY / PERF_RUNS / PERF_OUT handling in `main`) — no test for unknown `PERF_ONLY` error, non-positive/garbage `PERF_RUNS` error, or `PERF_OUT` append. AC requires behaviour "exactly as perf_core"; perf_core has no such tests either, so low severity. A small pure helper for env parsing would be testable; optional.
- examples/perf_frames.rs: `the_wide_grid_scenario_scrolls_down` and siblings assert only `timings.len()`; the real guard is the scenario's `Err` on a missing on-screen marker. That does catch the intended bugs (no scroll, tree not expanded), so acceptable. Not tested: the negative path (scenario returns `Err` when the precondition fails). Optional.
- Scenario parameters (100 000 × 200, 50 × 4 × 1 MB, 10 000 keys/tables, budgets 8/16/4/4 ms, frame counts 60/30/30/30) are not asserted anywhere; a typo in `SCENARIOS` or the constants would pass all tests. Cheap fix: one test pinning name/n/frames/budget per scenario (n and columns for the grids). Low severity, but this is the card's core acceptance data.
- Wall-time AC (< 2 min) is not testable in `cargo test`; verified only by running the example — outside this facet.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
