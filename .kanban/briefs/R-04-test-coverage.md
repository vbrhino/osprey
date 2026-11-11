# Review brief R-04 — facet: test-coverage

You review ONE facet of card R-04. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want measured numbers for the data paths that scale with result size, so that performance work starts from a baseline and regressions show.

## Scope

- new `examples/perf_core.rs`

## Out of scope

- fixing any hot spot
- UI frame scenarios (R-07)
- asserts inside `cargo test`

## Acceptance criteria

- [ ] scenarios, each with its budget: `ingest_1m` (1 000 000 × 10 through `Batcher` + `ResultSet::append`, as `examples/bench_ingest.rs`) ≤ 1000 ms; `sort_number_1m` ≤ 1000 ms; `sort_text_1m` (mixed case and non-ASCII words) ≤ 1000 ms; `export_csv_1m` (1 000 000 × 10 to a `Vec<u8>`) ≤ 1500 ms; `clone_set_1m` (`ResultSet::clone` of the 1M × 10 set — what sort, export and pin do on the UI thread today) ≤ 2 ms; `kv_shape_100k` (`kv::reply::shape` of a 100 000-element array reply) ≤ 100 ms
- [ ] each scenario runs `PERF_RUNS` times (default 5; 3 for the 1M ones), prints one JSON line `{"scenario","n","median_ms","p95_ms","max_ms","budget_ms","over"}` to stdout and a table to stderr; `PERF_OUT=<file>` also appends the JSON lines there; `PERF_ONLY=<name>` runs one scenario
- [ ] the program never fails on a budget (exit 0); it marks `over: true`
- [ ] data is built deterministically (fixed seed, no new dependency); `cargo run --release --example perf_core` finishes in under 2 minutes on this machine (report the table in the card report)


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
