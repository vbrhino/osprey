# Review brief P-05 — facet: test-coverage

You review ONE facet of card P-05. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to run one script past the read-only gate when I explicitly allow it, and to cancel a query that runs too long, so that read-only stays the default without blocking me and a bad query never holds the app.

## Scope

- `src/db/worker.rs`: `allow_write`, cancel, tests
- `tests/live.rs`: live tests

## Out of scope

- UI (P-10)

## Acceptance criteria

- [ ] `Execute { allow_write: true }` on a read-only connection skips the gate and the backstop transaction for that command only; the next `Execute` without it is gated again (live: `SELECT 1 AS x INTO #t` succeeds with it, fails without it)
- [ ] `allow_write` on a connection that is not read-only changes nothing
- [ ] the cancel flag is cleared at the start of each `Execute`
- [ ] while a query streams or waits for its first row, a set flag is seen within ~100 ms: the stream and client are dropped, the worker reconnects with the kept config, re-runs `USE` of the database it was in, sends `QueryFailed { message: "cancelled" }`, then `ContextChanged` if the key differs from before (live: `WAITFOR DELAY '00:00:30'; SELECT 1` on a non-read-only connection is cancelled in < 2 s and a following `SELECT DB_NAME()` runs in the same database)
- [ ] a failed reconnect after cancel sends `QueryFailed("cancelled")` then `Disconnected`
- [ ] rows already sent before the cancel stay sent (the UI keeps them)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
