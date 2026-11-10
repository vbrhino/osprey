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

VERDICT: rework
KANBAN-DONE P-05
