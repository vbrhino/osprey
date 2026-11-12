# Review brief A-21 — facet: test-coverage

You review ONE facet of card A-21. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Cancel to stop anything that waits on the server, so that a half-open connection never hangs the app.

## Scope

- every await on the SQL client goes through the cancellable wait; tree and catalog requests can be cancelled

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live with a half-open proxy: Cancel returns within 1 s
- [ ] a tree request can be cancelled (test)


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

# A-21 review — test-coverage r2

Delta judged: 53c6812. `cargo test -q --lib` not rerun for live tests (ignored, need MSSQL_TEST_*).

## r1 findings

1. Fixed — `a_tree_request_on_an_open_reader_can_be_cancelled_without_losing_the_connection` explores healthy first (reader open), then stalls and cancels.
2. Fixed — same test asserts message is exactly `"cancelled"` (dropping the `checked` early return would append `; cancelled`) and `assert_silent` (no Disconnected/lost event).
3. Fixed — `a_stale_cancel_flag_does_not_cancel_the_next_tree_request`; fails if the reset in `handle` is removed.
5. Fixed — `every_command_that_waits_on_the_server_can_be_cancelled` covers Definition, TableDetails, ScriptSubject, Search, ReadSchema, LoadCatalog, UseDatabase, Health, each on a fresh stalled worker, message `"cancelled"` and < 1 s.
6. Not required (low priority in r1).
7. Fixed — `a_wait_ends_on_the_flag_and_otherwise_returns_the_answer` covers `cancellable` and `wait_for` with flag unset and set.

## Not fixed

4. src/db/worker.rs (`checked` Cancelled arm; `execute` cancel arms for the plan-request drain, plan-off drain, and ROLLBACK drain) — still no test. Only the BEGIN arm (read-only test) and the batch arm are covered. A wrong flag in any of these arms (e.g. `cancelled` left false after a plan-off cancel, so the query reports success or a lost connection) passes the suite. No new defect introduced by the fix.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
