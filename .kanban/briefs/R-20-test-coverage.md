# Review brief R-20 — facet: test-coverage

You review ONE facet of card R-20. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want sorting a million text rows to take under a second, so that local sort stays instant on big results.

## Scope

- `src/model/sort.rs`

## Out of scope

- other sort kinds

## Acceptance criteria

- [ ] text keys are case-folded once per row before sorting (ASCII rows without allocation where possible, e.g. compare with `eq_ignore_ascii_case`-style byte folding; non-ASCII rows folded into an owned `String` once)
- [ ] every existing `model::sort` test passes unchanged (order identical, stable, NULL placement)
- [ ] a new test: non-ASCII case pairs (`Élan` / `élan` / `Zebra`) sort as before
- [ ] `PERF_ONLY=sort_text_1m cargo run --release --example perf_core` before and after: report both medians; after ≤ 1000 ms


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
