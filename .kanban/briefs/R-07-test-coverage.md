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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
