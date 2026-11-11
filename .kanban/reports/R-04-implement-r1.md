# R-04 implement r1

## Changed
- `examples/perf_core.rs` (new). No Cargo.toml change.
- Six scenarios; set built once by `ingest_1m` (last run's set) and reused; built untimed when `PERF_ONLY` selects a later one.
- Deterministic xorshift64 data (fixed seed): 5 random int cols, 5 nvarchar cols from 64 mixed-case/non-ASCII words.
- `over` = median > budget. Exit 0 on budget miss; unknown `PERF_ONLY` name errors.
- `PERF_RUNS`, `PERF_ONLY`, `PERF_OUT` as specified; JSON line to stdout, table to stderr.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.
`cargo run --release --example perf_core`: ~13 s total.

| scenario | n | runs | median ms | p95 ms | max ms | budget ms | |
|---|---|---|---|---|---|---|---|
| ingest_1m | 1000000 | 3 | 351.9 | 392.8 | 392.8 | 1000 | ok |
| sort_number_1m | 1000000 | 3 | 107.6 | 109.5 | 109.5 | 1000 | ok |
| sort_text_1m | 1000000 | 3 | 309.0 | 310.6 | 310.6 | 1000 | ok |
| export_csv_1m | 1000000 | 3 | 197.9 | 224.1 | 224.1 | 1500 | ok |
| clone_set_1m | 1000000 | 3 | 4.7 | 6.3 | 6.3 | 2 | OVER |
| kv_shape_100k | 100000 | 5 | 2.4 | 2.4 | 2.4 | 100 | ok |

## Open
- `clone_set_1m` is over budget (4.7 ms vs 2 ms): a real finding, not fixed (out of scope).
- No tests: the brief says the example has no tests and Cargo.toml is off limits, so a `#[cfg(test)]` module would never run.

KANBAN-DONE R-04
