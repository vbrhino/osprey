# M-14 review — test-coverage (r1)

Checked: `git diff build...HEAD` (only `examples/bench_ingest.rs`); `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean; `cargo run --release --example bench_ingest` → `ingest 1000000 rows x 10 cols: 104 ms, 46.7 MB text, 9648059 rows/s`, exit 0.

## Findings

- `examples/bench_ingest.rs:98-138` — the two `#[test]`s never run in the gate. Cargo examples default to `test = false`: `cargo test -q` runs 81 lib tests and 0 from the example; only `cargo test --example bench_ingest` runs them (2 pass). — A broken closing flush or a `row()`/`SCHEMA` mismatch would pass the gate the overseer and later cards run, so these tests catch nothing in practice. Fix: `[[example]] name = "bench_ingest"` with `test = true` in `Cargo.toml` (no new dependency), or have the gate run `cargo test --all-targets`.

Not findings:
- `ingest_keeps_the_rows_of_the_last_partial_chunk` catches a dropped `flush()`; `each_column_holds_its_own_value` catches `row()`/`SCHEMA` drift. Both are meaningful once they run.
- Output line and the 1 000 000-row assert live in `main`; the overseer checks them by running the example (AC 1, 4). Untested `main` is acceptable for a bench binary.

VERDICT: rework
KANBAN-DONE M-14
