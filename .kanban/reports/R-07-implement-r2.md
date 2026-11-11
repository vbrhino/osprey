# R-07 implement r2

## Changed
- `examples/perf_frames.rs` only.
  - `main` env handling moved into `check_only` / `parse_frames` (same messages, same behaviour).
  - New tests: scenario table pinned (names, n, frames, budgets, grid columns, cell bytes); a scenario whose content never shows returns `Err`; `PERF_ONLY` / `PERF_RUNS` validation. 10 tests total.
  - `names_of` renamed `items_named` (shadowed `names`).

## Not done
- Registering `perf_frames` with `test = true` in `Cargo.toml`: the brief forbids editing `Cargo.toml` and limits boundaries to this file. The tests run with `cargo test --example perf_frames` (10 pass), not with plain `cargo test`. Owner: add `[[example]] name = "perf_frames" test = true` (same for `perf_core`) if wanted.
- No test for `PERF_OUT` append (needs a file in `main`; low severity).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green; `cargo test --example perf_frames` 10 passed; release run unchanged (all four OVER, report-only).

KANBAN-DONE R-07
