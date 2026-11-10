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

# P-05 review — test-coverage, round 3

Scope: the r2 finding against `2a6cea7..c20ad92` (`tests/live.rs` only). `cargo fmt --check`, clippy and `cargo test -q` are green: 276 unit tests pass and 30 live tests compile but have not been run. `--list` shows 30 live tests, so this is the worktree's own binary and not a stale one from the shared target dir.

## r2 finding

| r2 finding | Status |
|---|---|
| `ContextChanged` when the key differs after a reconnect is untested | **Fixed.** `a_reconnect_that_cannot_move_back_reports_the_database_it_landed_in` uses `DENY CONNECT` on `LIVE_DATABASE` while the query runs, so the reconnect's `USE` fails. It asserts `QueryFailed("cancelled")`, then `ContextChanged(key)` with `key.database != LIVE_DATABASE`, then checks `DB_NAME()`. It fails if `ContextChanged` is skipped (the `recv_timeout` unwrap panics) or if it comes before `QueryFailed` (the next event is missing). The `DB_NAME()` check stops it from passing when the `DENY` did not take effect. |

## New defect from the fix

- `tests/live.rs:25`, `:270–302`, `:896–931`, `:937–1009`: **two live tests now share the scratch login `LIVE_LOGIN` and run in parallel.**
  - The documented command is `cargo test --test live -- --ignored`, and libtest runs tests on several threads by default. Neither the module doc nor `.cargo/config.toml` sets `--test-threads=1` or serializes these tests.
  - `a_cancel_whose_connection_cannot_reopen_reports_disconnected` and the new `a_reconnect_that_cannot_move_back_…` both start by dropping and re-creating `mssql_ui_live_cancel`, and both connect as it.
  - The first test also runs `ALTER LOGIN … DISABLE`. Whichever test sets up second drops the other's login, or fails on `DROP LOGIN` because that login is still logged in. A `DISABLE` that lands before the other test connects makes that connect fail.
  - Result: the cancel tests fail intermittently on a full live run. A test flagged as flaky stops being trusted, and both this test and the AC 5 test stop guarding anything.
  - Before this round, only one test used the login. The fix is what made the collision possible.
  - Fix: give each test its own login (pass the name to `scratch_login` / `drop_scratch_login`, e.g. `…_cancel_disconnect` and `…_cancel_context`). Alternatively, serialize the two tests with a shared `static Mutex<()>` lock.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
