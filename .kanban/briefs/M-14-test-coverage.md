# Review brief M-14 — facet: test-coverage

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

# M-14 review — test-coverage (r1)

Checked: `git diff build...HEAD` (only `examples/bench_ingest.rs`); `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean; `cargo run --release --example bench_ingest` → `ingest 1000000 rows x 10 cols: 104 ms, 46.7 MB text, 9648059 rows/s`, exit 0.

## Findings

- `examples/bench_ingest.rs:98-138` — the two `#[test]`s never run in the gate. Cargo examples default to `test = false`: `cargo test -q` runs 81 lib tests and 0 from the example; only `cargo test --example bench_ingest` runs them (2 pass). — A broken closing flush or a `row()`/`SCHEMA` mismatch would pass the gate the overseer and later cards run, so these tests catch nothing in practice. Fix: `[[example]] name = "bench_ingest"` with `test = true` in `Cargo.toml` (no new dependency), or have the gate run `cargo test --all-targets`.

Not findings:
- `ingest_keeps_the_rows_of_the_last_partial_chunk` catches a dropped `flush()`; `each_column_holds_its_own_value` catches `row()`/`SCHEMA` drift. Both are meaningful once they run.
- Output line and the 1 000 000-row assert live in `main`; the overseer checks them by running the example (AC 1, 4). Untested `main` is acceptable for a bench binary.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
