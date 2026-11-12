# Review brief F-02 — facet: test-coverage

You review ONE facet of card F-02. You do not fix anything; you do not commit.

## The card
## Story

As a developer or DBA, I want the usual SQL Server health queries bundled, so that locks, waits and index advice are one click away.

## Scope

- `diagnostics/mssql/{locks,open-transactions,waits,index-usage,missing-indexes}.sql`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] locks: grouped by session, resource type, object/index name, mode, status with a count (`sys.dm_tran_locks` × `sys.partitions`/`sys.objects`, `GROUP BY`); WAIT rows first
- [ ] open transactions: start time, age, log bytes, database, last statement, sleeping, `is_me` (`sys.dm_tran_session_transactions`, `sys.dm_tran_active_transactions`, `sys.dm_tran_database_transactions`) plus `log_reuse_wait_desc` per database
- [ ] waits: `sys.dm_os_wait_stats` without benign waits (a fixed exclusion list), `delta-key: wait_type`; missing indexes: improvement measure `avg_total_user_cost * avg_user_impact * (user_seeks + user_scans)`, a `create_index` column with equality, then inequality columns, then INCLUDE, plus the engine start time; index usage: left join from `sys.indexes`, `unused` when reads = 0 and updates > 0 except PK/unique
- [ ] each script passes the gate test and runs on 14330 with its columns (live test per script)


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

# F-02 review — test-coverage (r2)

Checked: `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` clean (live tests ignored, judged by reading).

## r1 findings
- missing-indexes vacuous when empty — fixed: seeds a miss in a scratch DB, retries, `expect`s the row, asserts columns.
- create_index composition — fixed: asserts equality/inequality/included columns and the `([eq], [ineq]) INCLUDE ([payload])` tail.
- improvement ordering / engine_started — fixed: DESC window check, >0, `engine_started` present.
- waits benign list vacuous — fixed: runs WAITFOR, asserts it is in raw counters first; also asserts `wait_ms` DESC.
- delta-key — fixed: unit test `the_bundled_waits_script_diffs_by_wait_type`.
- locks count/GROUP BY/is_me — fixed: 3 locked rows → one RID/X/GRANT group with `locks = 3`; `is_me` 0 on the WAIT row, 1 on the reader's.
- open-transactions — fixed: started/age_s/last_statement present, `is_me = 1` via holder's own run, log-reuse set has ≥4 rows, none null.
- index-usage — fixed: unique index exempt, PK exempt, heap listed with `unused = 0`/`reads = 0`.
- `column_names` panic — fixed (empty-safe).

## New defects from the fixes
None blocking. Note (non-blocking): `hold_row_lock` creates the table only if absent, so a leftover 1-row table from an aborted run would make the `locks = 3` assertion fail until dropped; self-heals after the next successful cleanup.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
