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

# F-03 review — test-coverage (r1)

Ran nothing live (no MSSQL_TEST_* env); judged from diff + SQL.

- tests/live.rs:3640-3708 — `n/a` for unreadable/missing backups (AC 2) has no assertion. A never-backed-up DB (e.g. `tempdb`) must show `last_full_backup = 'n/a'`; replacing a COALESCE default with NULL or '' passes today. Add that row check. Note also: if msdb is truly unreadable the whole query errors (LEFT JOIN on msdb.dbo.backupset), no `n/a` — AC untested and arguably unimplemented.
- tests/live.rs:3640-3708 — column list for "Database properties" omits `diff_age_hours`, `log_age_hours`, `snapshot_isolation`, `state`, `files`; "Top queries by reads" omits `executions`/`avg_cpu_ms`; "Query Store top consumers" omits `executions`/`forced`; Agent jobs omits `last_run`; Deadlocks omits `victim_statement`. Dropping a column the card lists (age for diff/log, "duration") would not fail.
- tests/live.rs:3695-3706 — all seven scripts in one loop/test: first failure hides the rest; a typo in one script gives no signal on the other six. Prefer per-script assertion collection (collect failures, assert once) or separate tests.
- tests/live.rs — nothing asserts Query Store *on* behaviour: status `ok` rows, the regressed ratio/1.5× threshold and the 1h vs previous-7d split. A swapped window or inverted comparison passes. Needs a DB with Query Store enabled and seeded stats (or at least: with QS on, no 'Query Store is off' row appears).
- tests/live.rs:3720-3740 — Query Store-off test relies on `master` having QS off; asserts via a pre-check so fails loudly, OK, but it only covers the off path of `actual_state > 0` (a read-only QS state, actual_state=1 vs 2, is untested).
- diagnostics/mssql/deadlocks.sql — `xml_deadlock_report` filter and the 24 h window are untested (no assertion that rows, if any, have `time` within 24 h and a `deadlock_xml` containing `<deadlock`). Cheap to add: assert all returned `time` values >= now-24h and xml parses.
- diagnostics/mssql/top-queries-*.sql — "grouped by query_hash" is untested: no check that `query_hash` is unique across rows, nor that the CPU script is ordered by CPU and the reads script by reads (swapped ORDER BY passes; the two scripts are near-identical copies). Assert `total_cpu_ms` desc in CPU, `total_reads` desc in reads.
- src/diag/mod.rs:276-282 — new `delta-key: query_hash` headers on both top-queries scripts have no unit test (existing test only covers waits). Dropping the header silently breaks Compare.
- src/diag/mod.rs:310 — `len() == 14` just restates the table; low value but harmless (not a finding on its own).

Gate test and listing test do cover all new scripts via BUNDLED / title list: OK.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
