# M-08 — implement report (r3)

Branch `kanban/M-08`, commit `6a61a96 M-08: address review: a live test for the rows a batch loses to a run-time error`.
Earlier: r1 `9d4d2dc`, r2 `6e74307`. Verdicts on r2: architecture **accept** (no findings), test-coverage **rework** (one finding).

## Changed files

| File | What |
|---|---|
| `tests/live.rs` | +20 lines: one new ignored live test. No source change — the code the finding is about was already in `run_batch` from r2 |

## Finding and fix

| Review finding (r2) | Fix |
|---|---|
| tc: no test reaches the `flush(&mut open)?` that runs after a failed stream — in the `GO` failure test batch 1 ends normally and batch 2 fails before opening a set, so a regression like `let rows = streamed?;` before the flush would drop rows read in the failing batch and all 5 live tests would still pass | new `a_batch_that_fails_after_its_rows_still_delivers_them`: one batch `SELECT 1 AS one; RAISERROR('boom', 16, 1)`. The row is younger than `CHUNK_AGE`, so nothing ships until the stream errors; asserts `sequence == ["started(0)","rows(0)","failed"]`, `chunks == [(0,1)]` and `QueryFailed` carrying `boom` |

Checked against the vendored driver source that this test really exercises the error path:
`QueryStream::poll_next` skips the `ERROR` token (`_ => continue`) and `try_unfold` only yields the
remembered `Error::Server(..)` once the response is consumed (`conn.is_eof()`), so the row arrives as a
`Row` item and `try_next` fails afterwards — the async block returns `Err` and the flush after it is the
only thing that can deliver the pending row.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished dev profile` with `-D warnings` and no output, `cargo fmt --check` clean,
`80 passed; 0 failed; 2 ignored` unit tests, `tests/live.rs` compiles with `6 ignored`.

## Left open

- **Live tests still not run here** — no `MSSQL_TEST_PASSWORD` in this environment, Docker daemon not
  running, and the local arbiter blocks both network probes (`nc`) and credential searches. The
  reviewer's gate stands: run `MSSQL_TEST_PASSWORD=<pw> cargo test --test live -- --ignored` once
  against a server on `localhost:1433` (`sa`, `trust_cert`) before accept.
- Expectations that run has to confirm: `SELECT 1` → `ColumnType::Int4`; the failed-batch message
  containing `NoSuchTableHere`; the run-time failure message containing `boom`; and that the asserted
  event sequences hold in the order written.
- Out of scope per card: cancel, PRINT/info messages, rows-affected counts.

KANBAN-DONE M-08
