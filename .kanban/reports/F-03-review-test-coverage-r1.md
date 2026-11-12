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
KANBAN-DONE F-03
