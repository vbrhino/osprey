# M-08 — review test-coverage (r2)

Scope: `git diff build...HEAD` (9d4d2dc + 6e74307). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green: 80 passed, 2 ignored unit tests; 5 ignored in `tests/live.rs`.

How the r1 findings were handled:
- Set numbering across batches: fixed by the new test `set_index_counts_across_batches`.
- Order of the leftover flush and `ResultStarted`: fixed by `sequence` with three rows in set 0.
- `CapacityError` message: fixed by the unit test `an_overlarge_result_says_result_too_large`.
- Rows read before a failure: not fixed, see below.

## Findings

- `src/db/worker.rs:297` / `tests/live.rs:243` — **no test reaches the flush that runs after an error.** Since r2, a set ends with its batch. So in the `GO` failure test, batch 1's row goes out at the normal end of batch 1, and batch 2 fails before it opens any set. The `flush(&mut open)?` after a failed `streamed` therefore never has anything to send in any test. A plausible regression, such as `let rows = streamed?;` before the flush, or an early return out of the async block, would silently drop the rows read before an error in the same batch. All 5 live tests would still pass. That is the case the r2 doc comment promises: "the last chunk goes out even when the batch fails". Fix: add a live test with a single batch that fails at run time after some rows, e.g. `SELECT 1 AS one; RAISERROR('boom', 16, 1)`. Assert `sequence == ["started(0)", "rows(0)", "failed"]` and `chunks == [(0, 1)]`. The pending row is younger than 50 ms, so only the error-path flush can deliver it.
- `tests/live.rs` (whole file) — **the live tests are still unrun.** `MSSQL_TEST_PASSWORD` is not set here either. Two expectations are unconfirmed until someone runs `MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored` once before accept: `Int4` for `SELECT 1`, and `NoSuchTableHere` in the message. The same run confirms that the event sequences hold. This is a gate for accept, not a code change.

VERDICT: rework
KANBAN-DONE M-08
