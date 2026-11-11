# R-04 implement r2

## Changed (`examples/perf_core.rs` only)
- Tests added (test-coverage findings 1-6): partial-chunk ingest, column order and determinism, distinct/mixed-case/non-ASCII words, summary for 1/2/3/5 runs, JSON key set and rounding, `runs_for` and `is_over`.
- Extracted pure `runs_for` and `is_over` so they are testable.
- `words()` now yields 64 truly distinct words (pair of syllables by `i % 12`, `i / 12`); the doc matched neither before.
- Invalid or zero `PERF_RUNS` is now an error, like an unknown `PERF_ONLY`.
- `ingest` doc says row generation is part of the timed work (architecture finding; kept, not prebuilt: 10M `ColumnData` would not fit the budget of the scenario's memory).
- Not done (minor taste items): string dispatch in `run`, `.0` noise.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.
`cargo test -q --example perf_core`: 6 passed.
Full run (release): clone_set_1m 4.2 ms (OVER, budget 2), ingest/sort/export/kv within budget (sort_text_1m 589 ms, export_csv_1m 158 ms, kv_shape_100k 1.5 ms).

## Open
- `cargo test -q` runs 0 tests of this example: examples default to `test = false` and Cargo.toml is off limits. The tests run with `cargo test --example perf_core`. Enabling them in the normal run needs `[[example]] name = "perf_core" test = true` in Cargo.toml (overseer decision).

KANBAN-DONE R-04
