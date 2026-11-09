# M-08 — implement report (r2)

Branch `kanban/M-08`, commit `6e74307 M-08: address review: a set ends with its batch, sets numbered across all batches`.
r1 was `9d4d2dc`. Verdicts in r1: architecture **rework**, test-coverage **rework**, code-guidelines **accept**.

## Changed files

| File | What |
|---|---|
| `src/db/worker.rs` | `execute` / `run_batch` restructured: the `Batcher` is local to one batch and flushed at the end of that batch; `set_index` is a plain "next set" counter; sends go through two local closures; one new unit test |
| `tests/live.rs` | `sequence()` order helper, new across-batches test, order/chunk assertions in the existing tests |

## Findings and fixes

| Review finding (r1) | Fix |
|---|---|
| arch: the `Batcher` outlives its batch — the tail of a batch's last set only ships at the next batch's `Metadata` or at the end of the script (`WAITFOR DELAY` / `UPDATE` in a later batch holds it up) | `run_batch` now owns `open: Option<(usize, Batcher)>` and flushes it when its stream ends. A set ends no later than its batch; `execute` has no trailing flush |
| arch: `&mut Option<Batcher>` + `&mut usize` threaded across batches, 7-parameter `run_batch`, `set_index` bumped only when a previous batcher existed | `run_batch(client, batch, query_id, &mut set_index, events, notify)` — 6 params, no batcher threading; `set_index` is "the index the next set gets", incremented unconditionally after `ResultStarted` |
| arch: flush "and on its error path" | The stream loop is an inline `async { … }.await` block whose result is kept in `streamed`; the flush runs after the block on every path (stream end, server error, `CapacityError`, UI gone) and `streamed` is returned unchanged |
| tc: no test numbers sets across batches (a per-batch counter reset would pass) | new `set_index_counts_across_batches`: `SELECT 1 AS a GO SELECT 2 AS b` → `chunks == [(0,1),(1,1)]`, `QueryDone { total_rows: 2 }` (also covers `total_rows` summing over batches) |
| tc: rows read before a failure are never checked | error test now asserts `sequence == ["started(0)","rows(0)","failed"]` and `chunks == [(0,1)]`: the row must be delivered, and before `QueryFailed` |
| tc: `CapacityError → "result too large"` untested | unit test `an_overlarge_result_says_result_too_large`: `QueryError::from(CapacityError).to_string() == "result too large"` |
| tc: "flush pending rows first, then `ResultStarted`" untested (order never checked) | `sequence()` collapses consecutive chunks of one set and asserts the order; `two_selects_in_one_batch…` now uses a 3-row first set so the flush is a real remainder: `["started(0)","rows(0)","started(1)","rows(1)","done"]` |
| cg: the same `send(… Rows …)` + abandon check four times, `if let … && !send(…)` chains | two local closures in `run_batch`: `emit(event) -> Result<(), QueryError>` and `flush(&mut open) -> Result<(), QueryError>`; every send site is one line, no let-chains. Kept as closures, not `fn` items, to stay inside the brief's "at most two private helpers" (`run_batch`, `columns_of`) |
| cg: `if let Some(set) = …` nesting the hot row loop | `let Some((index, batcher)) = open.as_mut() else { continue };` |
| cg: `Err(RecvTimeoutError::Timeout \| …Disconnected) => break` | `Err(_) => break` |

Behaviour unchanged where the reviews accepted it: chunk size/age constants, `columns.clone()` per set, borrowed cells, driver error text in `QueryFailed`, `QueryError::Abandoned` for a UI that went away.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished dev profile` (no warnings, `-D warnings`), `cargo fmt --check` clean,
`80 passed; 0 failed; 2 ignored` unit tests (one more than r1), `tests/live.rs` compiles with `5 ignored`.

## Left open

- **Live tests still not executed here**: no `MSSQL_TEST_PASSWORD` in this environment, Docker daemon
  not running, and the local arbiter blocks both network probes and credential searches. They compile
  and are `#[ignore = "needs MSSQL_TEST_PASSWORD"]`. Someone with a server on `localhost:1433` should
  run `MSSQL_TEST_PASSWORD=<pw> cargo test --test live -- --ignored` once before accept.
- Two live assertions remain unverified guesses until that run: `SELECT 1` reporting
  `ColumnType::Int4`, and the failed-batch message containing `NoSuchTableHere`.
- Not implemented (out of scope per card): cancel, PRINT/info messages, rows-affected counts.

KANBAN-DONE M-08
