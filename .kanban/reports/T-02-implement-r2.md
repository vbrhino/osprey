# T-02 implement r2

Addresses test-coverage review r1.

## Changed
- `src/ui/complete.rs` tests: `the_limit_counts_label_prefixes_and_earlier_column_prefixes` (label prefix toward limit, schema skip, earlier column prefixes) and `ascii_and_non_ascii_names_and_filters_match_without_case` (upper-case filter, filter longer than name, non-ASCII names/filters).
- `examples/perf_core.rs`: `complete_20k` now checks each tail's first candidate (keyword / object / column), so a tail that stops hitting its trigger fails instead of timing another path.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.
`PERF_ONLY=complete_20k PERF_RUNS=100 cargo run --release --example perf_core`: median 0.26 ms, p95 0.28 ms.

## Open
- `is_over` gates all perf scenarios on the median, not p95 (shared harness, out of this card's scope); p95 is reported.

KANBAN-DONE T-02
