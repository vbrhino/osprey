# M-14 — Ingest benchmark example

You implement card M-14 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-14-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Write `examples/bench_ingest.rs`: build 1 000 000 rows × 10 columns (5 `I32`, 5 short `String` cells, e.g.
`format!`-free: reuse a few `&'static str`) through `write_cell` → `Batcher` → `ResultSet::append`, time it
with `std::time::Instant`, print the line from the acceptance criteria. Acceptance criteria in the card.

## Constraints
- Build the `ColumnData` values once outside the loop; the loop only references them.
- `main` returns `Result<(), Box<dyn std::error::Error>>`; no `unwrap`.

## Pointers
- `src/db/protocol.rs`, `src/model/result.rs`, `src/model/cell.rs` (done).

## Boundaries
Only `examples/bench_ingest.rs`.

## Acceptance criteria
- [ ] `cargo run --release --example bench_ingest` exits 0 and prints `ingest 1000000 rows x 10 cols: <ms> ms, <MB> MB text, <rows/s> rows/s`
- [ ] the loop uses `write_cell` on `ColumnData::I32` and `ColumnData::String` values, a `Batcher` (2 000 rows, 50 ms) and `ResultSet::append` into one final set, like the worker does
- [ ] the final set's `row_count()` is asserted to be 1 000 000
- [ ] target < 1 000 ms on this machine (checked by the overseer; not a test)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# M-14 review — test-coverage (r1)

Checked: `git diff build...HEAD` (only `examples/bench_ingest.rs`); `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean; `cargo run --release --example bench_ingest` → `ingest 1000000 rows x 10 cols: 104 ms, 46.7 MB text, 9648059 rows/s`, exit 0.

## Findings

- `examples/bench_ingest.rs:98-138` — the two `#[test]`s never run in the gate. Cargo examples default to `test = false`: `cargo test -q` runs 81 lib tests and 0 from the example; only `cargo test --example bench_ingest` runs them (2 pass). — A broken closing flush or a `row()`/`SCHEMA` mismatch would pass the gate the overseer and later cards run, so these tests catch nothing in practice. Fix: `[[example]] name = "bench_ingest"` with `test = true` in `Cargo.toml` (no new dependency), or have the gate run `cargo test --all-targets`.

Not findings:
- `ingest_keeps_the_rows_of_the_last_partial_chunk` catches a dropped `flush()`; `each_column_holds_its_own_value` catches `row()`/`SCHEMA` drift. Both are meaningful once they run.
- Output line and the 1 000 000-row assert live in `main`; the overseer checks them by running the example (AC 1, 4). Untested `main` is acceptable for a bench binary.



