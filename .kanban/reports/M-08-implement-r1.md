# M-08 — implement report (r1)

Branch `kanban/M-08`, commit `9d4d2dc M-08: DB worker: stream query results in chunks`.

## Changed files

| File | What |
|---|---|
| `src/db/worker.rs` | filled the `execute` stub: batch loop over `split_batches`, streaming of one batch (`run_batch`), column mapping (`columns_of`), `QueryError`, chunk constants |
| `tests/live.rs` | new: 4 ignored live-server tests + helpers |

No other file touched; no dependency added.

## How it works

- `execute` keeps one `Option<Batcher>` (the open set) and a `set_index` counter that runs across all
  batches; `CHUNK_ROWS = 2_000`, `CHUNK_AGE = 50 ms`.
- `run_batch` runs one batch through `client.simple_query` and pumps the `QueryStream` with
  `TryStreamExt::try_next`:
  - `QueryItem::Metadata` → flush the pending rows of the previous set under its own `set_index`,
    bump the counter, then `ResultStarted { set_index }` and a fresh `Batcher`.
  - `QueryItem::Row` → every cell through `write_cell` into `batcher.current()`, then
    `row_done(Instant::now())`; a ready chunk goes out as `Rows`.
- After the last batch the rest of the open set is flushed, then `QueryDone { total_rows, elapsed }`.
- Errors: `QueryError` (`#[from] tiberius::error::Error`, `#[from] CapacityError` →
  `result too large`, `Abandoned` for a UI that went away mid-stream). Any error breaks the batch
  loop; the rows already read are still flushed (they are on the user's grid) and then
  `QueryFailed { message }` carries the driver/server text (`Token error: 'Invalid object name …'
  on server … (code: 208, …)`).
- `ColumnMeta.type_name` is `format!("{:?}", column.column_type())`.
- No new public items; `execute` + 2 private helpers (`run_batch`, `columns_of`).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy `Finished dev profile …` (no warnings), `79 passed; 0 failed; 2 ignored`
(unit tests, incl. the M-07 worker tests), `tests/live.rs` compiled with `4 ignored`.

## Left open

- **The 4 live tests were not executed here**: no `MSSQL_TEST_PASSWORD` in this environment and no
  SQL Server reachable (Docker daemon not running, `nc` blocked by the local arbiter). They compile
  and are `#[ignore = "needs MSSQL_TEST_PASSWORD"]`. Run with
  `MSSQL_TEST_PASSWORD=<pw> cargo test --test live -- --ignored`.
- Two assertions in the live tests depend on server metadata and can only be confirmed against a real
  server: `SELECT 1` reporting `ColumnType::Int4`, and the failed-batch message containing
  `NoSuchTableHere`.
- Behaviour beyond the letter of the card, called out for review: pending rows of the open set are
  flushed **before** `QueryFailed`, so a query that fails after streaming shows what it did read.
- Not implemented (out of scope per card): cancel, PRINT/info messages, rows-affected counts.

KANBAN-DONE M-08
