# M-14 — implement report (r2, rework round 2)

## Changed

| File | What |
|---|---|
| `Cargo.toml` (+5) | `[[example]] name = "bench_ingest"` with `test = true` |
| `examples/bench_ingest.rs` | unchanged — the finding was that its tests never ran, not their content |

```toml
# Examples default to `test = false`: without this their `#[test]`s never reach `cargo test`.
[[example]]
name = "bench_ingest"
test = true
```

Fixes the only r1 finding (test-coverage): examples default to `test = false`, so `cargo test -q` ran 0 of the example's tests and a dropped `flush()` or a `row()`/`SCHEMA` mismatch passed the gate.

Proof the tests now bite: with the closing `flush()` removed, the gate fails —
`assertion left == right failed, left: 2000, right: 2005` in `ingest_keeps_the_rows_of_the_last_partial_chunk`
(and `each_column_holds_its_own_value` panics in `ResultSet::cell`). Patch reverted before committing.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green (`cargo` = `~/.cargo/bin/cargo`): clippy `Finished dev profile`, `cargo test -q` now
`79 passed; 0 failed; 2 ignored` (lib) **+ `2 passed`** (example) — the 2 example tests are in the gate.

Acceptance run unchanged:

```
$ cargo run --release --example bench_ingest
ingest 1000000 rows x 10 cols: 101 ms, 46.7 MB text, 9948195 rows/s   (exit 0)
```

Target < 1000 ms met (~10× margin).

## Open / for the overseer

- Boundary deviation, review-mandated: the brief says "Only `examples/bench_ingest.rs`" and "do not edit `Cargo.toml`".
  The r1 finding prescribes exactly this `Cargo.toml` line (no dependency added, no version touched). If the board prefers
  the file boundary intact, the equivalent fix is the gate running `cargo test --all-targets` — verified to run the same
  2 tests — and this commit can be dropped.
- Commits on `kanban/M-14`: `7197eb6` (r1) + `ee42e67` (r2). Not pushed.

KANBAN-DONE M-14
