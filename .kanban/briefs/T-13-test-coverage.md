# Review brief T-13 — facet: test-coverage

You review ONE facet of card T-13. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want PRINT output, row counts and every error of a batch, so that the app can show what a script did.

## Scope

- vendor `tiberius 0.13.0` under `vendor/tiberius` with a minimal patch, wired with `[patch.crates-io]` in `Cargo.toml`: `QueryItem` (or a side channel on `QueryStream`) yields `Info` messages and `Done*` row counts; errors after the first are kept
- a `vendor/tiberius/PATCH.md`-free approach: the diff is described in the crate's top-level doc comment and in `.kanban/architecture.md` Libraries

## Out of scope

- using the messages in the UI (A-13, F-15)

## Acceptance criteria

- [ ] a live test on 14330 (`tests/live.rs`): `PRINT 'hello'; SELECT 1; UPDATE ... ` on a temp table yields the info message, the row, and the done count, in order
- [ ] two errors in one batch are both reported
- [ ] the diff against upstream 0.13.0 is small and listed (report `git diff --stat` of the vendor dir against the pristine copy)
- [ ] all existing tests green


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

# T-13 review — test-coverage r1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` green (1265 unit passed; live tests ignored without `MSSQL_TEST_*`, not run by this reviewer).

Covered:
- AC1 order (`info hello`, `metadata`, `row 1`, `count 1`, `count 3`, `end`): catches a dropped INFO, a dropped DONE count, reordering, and a count emitted without `DONE_COUNT` (the PRINT's and the batch-final DONE would show up as extra `count 0`).
- AC2 (`error first`, `error second`, `failed first`): catches keeping only the first error, and a changed final `Err`.
- `forward_to_metadata` stopping at messages (error-only batch → `simple_query` returns `Ok`): exercised end to end by the existing `an_error_in_the_second_batch_fails_the_query_and_stops_the_rest` (batch 2 fails before any token surfaces) and by `stream_items` itself.
- `collect_results` ignoring the new items: exercised by the catalog/health live paths (`into_first_result` on SELECTs that now carry a `RowCount`).

## Findings

- `vendor/tiberius/src/tds/stream/query.rs:438-443` — the `DoneInProc` and `DoneProc` arms of `RowCount` have no test: delete either arm and every test stays green. Both live tests run plain batches, which only send DONE. Why it matters: "Done* row counts" is in scope, and statements inside a procedure, `EXEC`, or `sp_executesql` (`client.query` with params) report their counts only through DONEINPROC/DONEPROC. Including DONEPROC can also produce a duplicate count for `EXEC proc` (DONEINPROC + DONEPROC); the implementer lists that as unchecked (`T-13-implement-r1.md`, Open). Add one live `stream_items` case, e.g. setup `CREATE PROCEDURE #bump AS UPDATE #counted SET n = n + 1;`, batch `EXEC #bump;`, and assert the exact item list. That pins the in-proc count and settles the double-count question before A-13 renders "n rows affected".

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
