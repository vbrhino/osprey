# P-05 implement report (round 2)

Round-1 verdicts: architecture **accept** (findings), code-guidelines **rework**, test-coverage
**rework**. All findings from the three reviews are addressed below.

## Changed

**`src/db/worker.rs`**

- `execute` (both reviews): the final `send` result is no longer dropped — one event is built in the
  `match` and `if send(..) { Ended::Reported } else { Ended::Gone }`, so a UI that dropped its
  receiver ends the thread instead of buying a context query first. The two near-duplicate arms are
  gone.
- `wait_for` — **real defect the test-coverage review found**: the flag was only read when a 50 ms
  wait timed out, so a result set whose rows arrive faster than that was never cancelled until it
  finished. The flag is now read on every answer too (`Ok(Ok(_)) if cancel.load(..)`), one relaxed
  atomic load per row.
- `reconnect_after_cancel` takes the dropped `Connection` by value (the caller does
  `connection.take()` in the `Execute` arm and holds it out of its slot for the length of the query).
  The unreachable `connection.take() → None` branch and its duplicated `QueryFailed("cancelled")`
  send are gone; the reconnect is `.ok().and_then(Result::ok)` instead of
  `Ok(Err(_)) | Err(_) => None`.
- Removed the redundant `use std::future::Future;` (`Future` is in the Rust 2024 prelude).

**`tests/live.rs`**

- `cancel_and_collect` now waits `STARTED` (250 ms) before it sets the flag and returns
  `(events, took)`. The racy pair from r1 — `send_query` immediately followed by
  `cancel.store(true)` — was wiped by the worker's clear at the start of `Execute`; the reason is
  written on the helper and on the constant.
- New: `cancelling_a_query_that_streams_rows_faster_than_the_poll_stops_it` —
  `SELECT TOP 5000000 … FROM sys.all_objects a CROSS JOIN sys.all_objects b`, cancel asked for after
  the first chunk: `QueryFailed("cancelled")` inside `CANCEL_WITHIN`, and the row total shows the
  query stopped early. This is the witness for the `wait_for` fix; it fails on the r1 code.
- New: `a_cancel_whose_connection_cannot_reopen_reports_disconnected` (AC 5) — a scratch login
  `mssql_ui_live_cancel` is created with the server's own test password, a second (`sa`) connection
  disables it while the query runs, the reconnect then fails: `QueryFailed("cancelled")` first,
  `Disconnected` next, and the following query answers `not connected` (no connection kept behind
  the UI's back). Login dropped again at the end, and re-dropped in setup.
- New: `a_stale_cancel_flag_does_not_stop_the_next_query` — flag set, then
  `WAITFOR DELAY '00:00:00.300'; SELECT 1`: `QueryDone`. This is the live witness the AC exists for;
  the unit test only shows the clear happens at all.
- `cancelling_a_query_that_waits_for_its_first_row_reopens_the_connection` also pins that nothing
  follows the `QueryFailed` when the reconnect lands back in the same database — the negative half
  of "`ContextChanged` if the key differs".
- `live_password()` / `sql_literal()` helpers, so the scratch login is created with the environment's
  password and never a literal one.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no findings; `276 passed; 0 failed; 3 ignored` (unit), `29 ignored` live tests
(compile; not run — the overseer runs them with `MSSQL_TEST_HOST/PORT/PASSWORD`), doc-tests
`2 passed`.

Committed on this branch: `2a6cea7 P-05: cancel is seen in a running stream, reconnect takes the
dropped connection, live tests pin the cancel paths` (not pushed).

## Left open

- **"`ContextChanged` when the key differs" after a reconnect — positive half untested.** Every way
  of making the database the session sits in unavailable (`OFFLINE`, `SINGLE_USER`, `DROP`) also
  kills the running query, so the witness would be a server error instead of a cancel. The one
  variant that should work — `DENY CONNECT DATABASE` to a scratch user from a second connection, so
  the session stays and the reconnect's `USE` fails — I cannot verify without a server, and I did
  not want to ship a live test I could not run. Covered: the same-database half (no `ContextChanged`)
  and the event order in both cancel tests (`QueryFailed` then nothing, or then `Disconnected`).
- **`Explain` does not clear the cancel flag** — still the P-04 placeholder; architecture.md:50 wants
  it cleared there too, so P-06 has to do it with the plans.
- **`.kanban/architecture.md:58`** ("Cancel / timeouts are deferred (tiberius has no attention
  signal)") contradicts lines 45-50 and this card. Out of this card's file scope; the architecture
  reviewer assigned it to the overseer.
- Nothing in the UI sets `cancel` or `allow_write` yet — P-10.
- The 250 ms `STARTED` wait is the one timing-dependent part of the cancel tests. If the DB thread
  has not reached the query by then the test fails loudly (no `QueryFailed`), it cannot pass for the
  wrong reason.

KANBAN-DONE P-05
