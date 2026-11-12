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
KANBAN-DONE F-03
