# M-14 review — test-coverage (r2)

Checked: `git diff 7197eb6..ee42e67` (only `Cargo.toml`: `[[example]] name = "bench_ingest"`, `test = true`); `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test -q` runs 2 tests from the example; both pass. `cargo run --release --example bench_ingest` → `ingest 1000000 rows x 10 cols: 99 ms, 46.7 MB text, 10090414 rows/s`, exit 0.

## Findings

None. r1 finding fixed: `cargo test` now runs the example's tests. The `[[example]]` entry keeps the default path and adds no dependency; the release run is unchanged.

VERDICT: accept
KANBAN-DONE M-14
