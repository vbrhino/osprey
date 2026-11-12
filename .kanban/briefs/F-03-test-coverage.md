# Review brief F-03 — facet: test-coverage

You review ONE facet of card F-03. You do not fix anything; you do not commit.

## The card
## Story

As a developer or DBA, I want the expensive queries, regressions, jobs and deadlocks bundled, so that performance work starts with facts.

## Scope

- `diagnostics/mssql/{top-queries-cpu,top-queries-reads,database-properties,query-store-top,query-store-regressed,agent-jobs,deadlocks}.sql`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] top queries (`sys.dm_exec_query_stats` grouped by `query_hash`, statement text, averages, `creation_time`) by CPU and by logical reads
- [ ] database properties: compatibility, recovery model, collation, RCSI, Query Store state, files with growth, last full/diff/log backup with age (msdb; `n/a` when unreadable)
- [ ] Query Store top consumers and regressed queries (last hour vs previous 7 days) from `sys.query_store_*`; with Query Store off the result says so (one row) instead of failing
- [ ] agent jobs: name, enabled, last outcome, duration, next run, running now (msdb `sysjobs`, `sysjobhistory`, `sysjobactivity`, `sysjobschedules`); deadlocks: `sys.fn_xe_file_target_read_file('system_health*.xel', …)` filtered on `xml_deadlock_report`, last 24 h, time and victim columns plus the XML
- [ ] each passes the gate test and runs on 14330 (Agent/Query Store may be empty there: assert columns, not rows)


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

# F-03 review — test-coverage (r2)

Re-review of r1 findings against 841bc9b. No live run (no MSSQL_TEST_* env).

## r1 findings
- n/a backups — fixed: `a_database_without_backups_shows_n_a_in_the_backup_columns` (tempdb, all six columns). Unreadable-msdb case still untested/unimplemented (script errors instead of `n/a`); needs a script decision, not a test fix — noted, not blocking.
- missing columns — fixed: expected lists now cover the card's columns.
- one-loop-hides-rest — fixed: failures collected, one assert.
- Query Store on — fixed: `query_store_scripts_list_what_ran_when_query_store_is_on` (scratch DB, flush, `ok` row with marker; regressed never says off). Regression threshold / 1h-vs-7d split still unasserted (needs seeded history; accepted limitation).
- top-queries order/unique hash — fixed: `top_queries_rank_by_their_own_measure_with_one_row_per_query_hash`.
- delta-key — fixed: `the_bundled_top_queries_scripts_diff_by_query_hash`.
- deadlocks filter — fixed (`<deadlock` per row). The 24 h window is still unasserted (cheap: all `time` >= now-24h); minor.

## New defects from the fix
- diagnostics/mssql/top-queries-{cpu,reads}.sql (rewritten to ROW_NUMBER/window form so statement text matches the offsets) — no test asserts the statement text. The pre-fix `MAX(sql_handle)` + offsets bug (wrong/garbled statement) would pass every current test, which only check column names, order and hash uniqueness. Add: run a uniquely-marked statement (e.g. `SELECT 'tq_marker' ...` repeated, as in the ranking test), find its row by `query_hash`/`statement`, assert `statement` contains the marker and no garbage prefix.
- tests/live.rs `top_queries_rank_...`: `query_hash` NULL rows (possible in dm_exec_query_stats) are filtered out of `hashes`, so `hashes.len() == rows.len()` fails spuriously when one NULL-hash group exists. Count NULLs separately or tolerate at most one.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
