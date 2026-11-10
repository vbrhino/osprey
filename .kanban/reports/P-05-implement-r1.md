# P-05 implement report (round 1)

## Changed

**`src/db/worker.rs`**

- `Connection` now keeps the `ConnConfig` it was opened with (`read_only` field dropped, it is
  `config.read_only`); the password stays inside the DB thread and is never formatted.
- `spawn` hands the same `Arc<AtomicBool>` it puts in `WorkerHandle.cancel` to the thread, and
  `run`/`handle` pass it down to the query.
- `Command::Execute`:
  - clears the cancel flag before anything else, also on the "not connected" path;
  - `guarded = config.read_only && !allow_write` — one flag drives both the gate and the backstop
    transaction, so `allow_write: true` skips both for that command only and the next `Execute` is
    gated again; on a connection that is not read-only it changes nothing.
- `execute` takes `guarded` + `cancel` and returns `Ended { Reported, Cancelled, Gone }` instead of a
  bool. A cancel skips the rollback drain (the connection is already going away) and returns
  `Ended::Cancelled`.
- `wait_for(work, cancel)`: `tokio::time::timeout(CANCEL_POLL = 50 ms, ..)` around the await, flag
  checked on elapsed. The future is `tokio::pin!`-ed and re-polled, never restarted, so a silent
  server is never asked the same batch twice; only the wait is restarted. Used around the first
  `simple_query` of a batch and around every `try_next()` (dropping `TryNext` is safe: `QueryStream`
  keeps its state in its token stream).
- `QueryError::Cancelled` ("cancelled") is the control signal; `run_batch` returns it after the
  existing flush, so rows already read — even one still held by the `Batcher` — go out before the
  failure.
- `reconnect_after_cancel`: takes the connection out (dropping client and socket, which aborts the
  server query), reconnects with the kept config under the connect timeout, sends
  `QueryFailed { "cancelled" }`, then `USE`s back into the database the connection was in and runs
  the context query — `ContextChanged` only when the key differs from the kept one. A reconnect that
  fails sends `QueryFailed { "cancelled" }` then `Disconnected` and leaves no connection.
- New unit test: `execute_clears_the_cancel_flag_before_it_starts`.

**`tests/live.rs`** (all `#[ignore]`, no server touched by me)

- helpers: `send_query`/`collect` split out of `run_query`, plus `run_overridden`,
  `cancel_and_collect`, `collect_until_rows`, `CANCEL_WITHIN = 2 s`.
- `the_write_override_runs_one_script_on_a_read_only_connection_and_gates_the_next` —
  `SELECT 1 AS x INTO #overridden` runs with the override, `#overridden` still holds its row (so no
  backstop transaction was opened), the next run without it is refused by the gate.
- `the_write_override_changes_nothing_on_a_normal_connection` — same write with `allow_write: true`
  on a non-read-only connection, and it keeps.
- `cancelling_a_query_that_waits_for_its_first_row_reopens_the_connection` — `WAITFOR DELAY
  '00:00:30'; SELECT 1` on a non-read-only connection in `tempdb`: `QueryFailed("cancelled")` within
  2 s, then `SELECT DB_NAME()` still answers `tempdb`.
- `a_cancel_keeps_the_rows_the_query_already_sent` — `SELECT 1 AS one GO WAITFOR …`: the row is
  delivered, then `failed`; the cancel is asked for only after that row arrived.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy no findings, `276 passed; 0 failed; 3 ignored` (unit), `26 ignored` live
tests (compile), doc-tests `2 passed`. Live tests were not run — the overseer runs them with
`MSSQL_TEST_HOST/PORT/PASSWORD`.

Committed on this branch: `aea47fa P-05: Worker: single-use override and query cancel` (not pushed).

## Left open

- **Failed reconnect after cancel has no test.** The reconnect uses the config that just worked, so
  no live test can make it fail, and the path is private. Implemented and read over; untested.
- **`Explain` does not clear the cancel flag yet.** `architecture.md` says the flag is cleared at the
  start of every `Execute` and `Explain`; `Explain` is still the P-04 placeholder and P-06 has to
  clear it when it implements plans.
- Nothing sets `cancel` or `allow_write` in the UI yet — that is P-10.
- `wait_for` arms one 50 ms timer per awaited item (per row), as the brief prescribes. If the
  streaming hot path ever needs it, one timer per slice instead of per row means a `select!` over a
  pinned sleep and the stream future.

KANBAN-DONE P-05
