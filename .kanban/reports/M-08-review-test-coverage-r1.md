# M-08 — review test-coverage (r1)

Scope: `git diff build...HEAD` (9d4d2dc). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green: 79 passed, 2 ignored unit tests; 4 ignored in `tests/live.rs`. The live tests were not run: port 1433 answers but `MSSQL_TEST_PASSWORD` is not set here, and the implementer did not run them either.

## Findings

- `tests/live.rs:211` (`an_error_in_the_second_batch…`) / `src/db/worker.rs:280` — **no test numbers sets across batches.** The AC says `ResultStarted { set_index }` counts "0, 1, … across all batches". Every test that gets a second set gets it from inside one batch (`two_selects_in_one_batch…`). The only multi-batch test stops after the first set. If `set_index` were reset per batch, or the batcher re-created per batch, every test would still pass. Fix: add a live test with `SELECT 1 AS a\nGO\nSELECT 2 AS b` that asserts `started == [0, 1]`, `chunks == [(0,1),(1,1)]` and `QueryDone { total_rows: 2 }`. That also covers `total_rows` summing over batches (`worker.rs:205`), which no test covers now.
- `tests/live.rs:218` — **the rows read before a failure are never checked.** Batch 1's row is still pending in the batcher when batch 2 fails, so only the final flush (`worker.rs:213`) delivers it. The implementer flagged this as deliberate. The test checks `started` and the last event, not `chunks`. If the flush were dropped or moved after `QueryFailed`, the test would still pass. Fix: assert `chunks(&events) == [(0, 1)]` and that the `Rows` event comes before `QueryFailed`.
- `src/db/worker.rs:171` — **the AC's `CapacityError → "result too large"` has no test.** A live test is impractical (it needs a 4 GiB chunk). A unit test `assert_eq!(QueryError::from(CapacityError).to_string(), "result too large")` in `worker.rs` is enough to catch the AC-mandated message changing or the conversion going to another variant.
- `tests/live.rs:134` — **"flush pending rows first, then `ResultStarted`" has no test.** The test checks `chunks` and `started` as separate lists, never their order in the stream. If set 0's remaining rows were sent after `ResultStarted{1}` (still tagged 0), the test would pass. Fix: assert the event sequence `ResultStarted(0), Rows(0), ResultStarted(1), Rows(1), QueryDone`. Have set 0 return a few rows so the flush is a real pending remainder.
- `tests/live.rs:144` / `:218` — **unverified assumptions.** Nobody has run these tests against a server. `SELECT 1` → `ColumnType::Int4` (rather than `Intn`) and the message containing `NoSuchTableHere` are guesses until someone runs `MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored` once before accept.

Not findings: the 50 ms age flush and the `Abandoned` path are covered or out of reach. `Batcher` unit tests cover age and size, and `Abandoned` needs a dropped receiver mid-stream. Neither is an AC edge worth a live test.

VERDICT: rework
KANBAN-DONE M-08
