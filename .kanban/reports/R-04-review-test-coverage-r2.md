# R-04 review — test-coverage, round 2

Checked commit 2eb9ece against the round-1 findings. `cargo test -q --example perf_core`: 6 passed. `cargo clippy --all-targets -- -D warnings`: clean.

Round-1 findings:
1. `ingest` partial-chunk flush — fixed: `ingest_keeps_the_rows_of_the_last_partial_chunk` (MAX_ROWS + 5).
2. `summarize` — fixed: `summary_of_one_two_three_and_five_runs`, unsorted input, median/p95/max for 1, 2, 3, 5 runs.
3. `json_line` — fixed: seven keys, 2-decimal rounding, boolean `over`.
4. `words()` — fixed: distinct count, non-ASCII, upper- and lowercase initials. The formula was rewritten to `SYLLABLES[index % 12] + SYLLABLES[(index / 12 + 3) % 12]`, and the distinctness test passes.
5. `row` order and determinism — fixed: five parseable ints then five non-empty words; two `ingest(1)` runs compare equal.
6. `runs_for` / `is_over` — fixed: extracted and tested (override beats default; median equal to budget is not over; above is). `PERF_RUNS` is now strict: invalid or zero returns an error instead of falling back silently.

New defects from the fixes: none. The `PERF_RUNS` error exit is not a budget failure, so the exit-0 criterion holds. It has no test, but it is a trivial `main` branch.

VERDICT: accept

KANBAN-DONE R-04
