# Review brief M-14 — facet: code-guidelines

You review ONE facet of card M-14. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want a repeatable number for the ingest hot path, so that performance-first is a measurement, not a slogan.

## Scope

- `examples/bench_ingest.rs`

## Out of scope

- criterion or any new dependency
- UI or network

## Acceptance criteria

- [ ] `cargo run --release --example bench_ingest` exits 0 and prints `ingest 1000000 rows x 10 cols: <ms> ms, <MB> MB text, <rows/s> rows/s`
- [ ] the loop uses `write_cell` on `ColumnData::I32` and `ColumnData::String` values, a `Batcher` (2 000 rows, 50 ms) and `ResultSet::append` into one final set, like the worker does
- [ ] the final set's `row_count()` is asserted to be 1 000 000
- [ ] target < 1 000 ms on this machine (checked by the overseer; not a test)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
