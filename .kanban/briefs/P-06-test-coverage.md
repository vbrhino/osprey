# Review brief P-06 — facet: test-coverage

You review ONE facet of card P-06. You do not fix anything; you do not commit.

## The card
## Story

As a user tuning a query, I want its estimated plan without running it and its actual plan when I run it, so that I see where the cost goes.

## Scope

- `src/db/worker.rs`: `Explain`
- `tests/live.rs`: live tests

## Out of scope

- parsing and showing plans (P-19, P-20)

## Acceptance criteria

- [ ] estimated (`actual: false`): `SET SHOWPLAN_XML ON` alone, then each batch, collecting the single XML cell of each result, then `SET SHOWPLAN_XML OFF` on every path (also after a failing batch); `Plan { xml }` then `QueryDone { total_rows: 0 }`
- [ ] if `SET SHOWPLAN_XML ON` fails, nothing else is sent and the result is `QueryFailed`
- [ ] estimated on a read-only connection: no gate (nothing executes), but inside the backstop transaction
- [ ] actual (`actual: true`): gate and backstop as for `Execute`; `SET STATISTICS XML ON` before, `OFF` after on every path; result sets stream as usual except a set whose only column is `Microsoft SQL Server 2005 XML Showplan`, which is collected into `Plan` instead
- [ ] the cancel flag works for `Explain` as for `Execute`
- [ ] live: estimated plan of `SELECT * FROM sys.objects` is one XML containing `<ShowPlanXML`; actual plan of `SELECT TOP 5 name FROM sys.objects` returns 5 rows and one plan; after either, `SELECT 1` returns rows normally (showplan is off again)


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

# P-06 review — test coverage, round 1

Scope: `git diff build...HEAD` (`src/db/worker.rs`, `tests/live.rs`). Unit suite green per `P-06-verify.log`; the six new live tests are `#[ignore]` and **unrun** (no `MSSQL_TEST_*` here either), so every live assumption below is unverified.

## Findings

- `tests/live.rs:1280` (`an_estimated_plan_on_a_read_only_connection_is_not_refused_and_writes_nothing`): the AC's "inside the backstop transaction" is not tested. The test passes even when the estimated plan runs with `guarded = false` and no `BEGIN TRANSACTION`: under SHOWPLAN the `SELECT INTO #planned` never runs, so `#planned` is absent anyway, and `@@TRANCOUNT = 1` comes from the follow-up `run_query`'s own backstop. The backstop matters here because the estimated path skips the gate, and a user script can turn showplan off itself. Fix: on `read_only_worker`, plan `SET SHOWPLAN_XML OFF\nGO\nSELECT 1 AS x INTO #planned` (estimated), then assert `OBJECT_ID('tempdb..#planned')` is NULL. Without the backstop the write lands. Keep the trancount check, which does catch a ROLLBACK sent before SHOWPLAN OFF.
- `tests/live.rs:1247` / `:1310`: only single-statement scripts are tested, so the "each batch, collecting … each result" part of the AC has no test. Two plausible bugs pass every test: `xml` reset per batch (only the last plan survives), and a plan set using up a `set_index` (with STATISTICS XML the plan set follows each statement's rows, so a second statement would be announced as `started(2)`). Fix: an estimated plan of `SELECT 1\nGO\nSELECT 2` asserting 2 XML documents, and an actual plan of `SELECT 1 AS a; SELECT 2 AS b` asserting `started(0)`, `started(1)`, 2 XML documents and `total_rows: 2`.
- `tests/live.rs:1369` (`a_plan_with_a_failing_batch_still_turns_its_request_off`): runs only `actual: false`. The AC also says "`STATISTICS XML OFF` after on every path" for actual plans, and no test covers the failure path there. A regression that ties OFF-after-failure to the estimated request would pass. Fix: run the same test for `actual: true` too (a loop over both, or a second test): `SELECT 1 AS one\nGO\nSELECT * FROM dbo.no_such_table`, then `SELECT 1` streams without a plan.
- `src/db/worker.rs:565` (the `SHOWPLAN_XML ON` failure branch): no test covers the AC "if `SET SHOWPLAN_XML ON` fails, nothing else is sent and the result is `QueryFailed`". The live server can't easily be made to fail it. It is fail-closed safety on an ungated path, so name the gap in the card rather than leaving it silently unverified. Not blocking.

## Covered adequately
- Estimated `Plan` then `QueryDone { total_rows: 0 }`, `<ShowPlanXML`, no `ResultStarted`, SHOWPLAN off afterwards: `:1247`.
- Actual: 5 rows streamed, one plan, plan rows not counted, STATISTICS off afterwards: `:1310`.
- Actual on a read-only connection: gate refuses, nothing runs: `:1342`.
- Cancel of an actual plan: `:1396`. The stale-flag clear is shared through `query()` and covered by `a_stale_cancel_flag_does_not_stop_the_next_query`.
- `Explain` without a connection answers its own `query_id` (catches a fall-through to the old placeholder): `worker.rs:900`.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
