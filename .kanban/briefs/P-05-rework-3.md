# P-05 — Worker: single-use override and query cancel

You implement card P-05 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-05-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
In `src/db/worker.rs`: honour `allow_write` and implement cancel as `.kanban/architecture.md` (Threads)
describes.

## Constraints
- Keep the `ConnConfig` of the open connection (password included) in the private connection state; it
  never leaves the DB thread and is never formatted.
- Poll: wrap each `try_next()` in `tokio::time::timeout(Duration::from_millis(50), ..)`; on elapsed, check
  `cancel.load(Ordering::Relaxed)`; dropping the `TryNext` future is safe because the stream keeps its
  state. Same around the first `simple_query` await.
- `WAITFOR` is refused by the gate: the live cancel test uses a connection with `read_only: false`.
Live tests (`tests/live.rs`, `#[ignore]`) read `MSSQL_TEST_HOST`, `MSSQL_TEST_PORT`, `MSSQL_TEST_PASSWORD`
(user `sa`), like the existing ones. You may not run them; the overseer does.

## Pointers
- `src/db/worker.rs` (N-08's connection state, execute, backstop), `tests/live.rs`.

## Boundaries
`src/db/worker.rs`, `tests/live.rs`.

## Acceptance criteria
- [ ] `Execute { allow_write: true }` on a read-only connection skips the gate and the backstop transaction for that command only; the next `Execute` without it is gated again (live: `SELECT 1 AS x INTO #t` succeeds with it, fails without it)
- [ ] `allow_write` on a connection that is not read-only changes nothing
- [ ] the cancel flag is cleared at the start of each `Execute`
- [ ] while a query streams or waits for its first row, a set flag is seen within ~100 ms: the stream and client are dropped, the worker reconnects with the kept config, re-runs `USE` of the database it was in, sends `QueryFailed { message: "cancelled" }`, then `ContextChanged` if the key differs from before (live: `WAITFOR DELAY '00:00:30'; SELECT 1` on a non-read-only connection is cancelled in < 2 s and a following `SELECT DB_NAME()` runs in the same database)
- [ ] a failed reconnect after cancel sends `QueryFailed("cancelled")` then `Disconnected`
- [ ] rows already sent before the cancel stay sent (the UI keeps them)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# P-05 review — test-coverage, round 2

Scope: r1 findings against `aea47fa..2a6cea7`. `cargo fmt --check`, clippy, `cargo test -q` green (276 unit; 29 live compile, not run).

## r1 findings

| r1 finding | Status |
|---|---|
| Racy first-row cancel test | **Fixed.** `cancel_and_collect` waits `STARTED` (250 ms) before setting the flag; a late worker fails loudly (no `QueryFailed`), never passes wrongly. |
| No cancel-while-streaming test; `wait_for` ignores flag on fast streams | **Fixed.** `wait_for` checks the flag on `Ok(Ok(_))`; `cancelling_a_query_that_streams_rows_faster_than_the_poll_stops_it` fails on r1 code (runs to `QueryDone`). |
| AC 5 failed reconnect untested | **Fixed.** `a_cancel_whose_connection_cannot_reopen_reports_disconnected`: login disabled mid-query → `QueryFailed("cancelled")`, `Disconnected`, then `not connected`. Pins order and that no connection is kept (matches the new `connection.take()` flow). |
| Stale flag vs a real query | **Fixed.** `a_stale_cancel_flag_does_not_stop_the_next_query` (300 ms `WAITFOR` > 50 ms poll) fails without the clear. |
| `ContextChanged` when key differs after reconnect | **Not fixed.** Only the negative half is pinned (silence after same-DB reconnect). Implementer left it open (implement-r2 "Left open"). |

## Findings

- `src/db/worker.rs:352–359` / `tests/live.rs` (missing) — the positive half of AC 4's "then `ContextChanged` if the key differs from before" is still untested. Today, a reconnect whose `USE` fails and that then sends nothing (or sends `ContextChanged` before `QueryFailed`) would pass every test. The UI would keep loading history and favorites for a database the connection is no longer in. The implementer's reason, that it can't be verified without a server, applies equally to the three live tests added this round. The setup they already built fits it:
  - Scratch login `LIVE_LOGIN` plus a user in a scratch DB (`LIVE_DATABASE`).
  - `UseDatabase` into that DB, then start `WAITFOR DELAY '00:00:30'`.
  - From `keeper`, `DENY CONNECT TO <user>` in that DB. The open session survives; the reconnect's `USE` fails.
  - Cancel, then assert `QueryFailed("cancelled")` followed by `ContextChanged(key)` with `key.database != LIVE_DATABASE`.

## New defects from the fix

None found. The `Execute` arm now holds the connection outside its slot (`connection.take()`). Every path puts it back or replaces it:
- gate refusal: puts it back
- `Reported`: puts it back
- `Cancelled`: the reconnect sets the new connection or `None`
- `Gone`: the thread ends



