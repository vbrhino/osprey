# F-02 review — test-coverage (r1)

Scope: `git diff build...HEAD`. Live tests are `#[ignore]` (need 14330); not run here, judged by reading.

## Findings

- tests/live.rs `missing_indexes_run_with_their_columns` — body sits in `if let Some(row) = rows.first()`; on a server with no recorded misses (the usual fresh 14330) nothing is asserted, not even the column list (a result with 0 rows has no column names via `column_names`). Test passes while the script is broken or the columns are wrong. Fix: seed a miss (table + repeated filtered query on an unindexed column) and retry like Locks, or assert columns from `Event::Rows` metadata even when empty.
- tests/live.rs same test — `create_index` only asserted `starts_with("CREATE INDEX")`. Criterion: equality columns, then inequality, then INCLUDE. A swapped order, a missing `, ` separator, or a dropped INCLUDE passes. Needs a seeded miss with equality + inequality + include, asserting the full string tail.
- tests/live.rs same test — `improvement` formula (`avg_total_user_cost * avg_user_impact * (user_seeks + user_scans)`) and DESC ordering, and `engine_started` non-null, are never asserted. Wrong measure (e.g. seeks only) goes undetected.
- tests/live.rs `waits_leave_out_the_benign_waits` — asserts only `SLEEP_TASK`/`WAITFOR` absent; the fixed exclusion list is otherwise untested. Also vacuous if those waits never accumulated (nothing proves they were present without the filter), so a removed exclusion passes on a quiet server. Cheap strengthening: run `WAITFOR DELAY '00:00:01'` first so WAITFOR is certainly in the DMV. No assertion on rows being non-empty or ordered by `wait_ms` DESC.
- `delta-key: wait_type` on waits.sql — no test of the bundled script's parsed `delta_key` (`src/diag/mod.rs` test only covers a synthetic header). Dropping the header line from waits.sql breaks the compare feature and no test fails. Add a unit test: bundled "waits" parses with `delta_key == Some("wait_type")`.
- tests/live.rs `locks_list_the_waiting_request_first...` — `locks` count column and the GROUP BY are not exercised (holder has a single row lock + IX/object locks; no grouping assertion, e.g. a multi-row update giving `locks > 1` for one key/mode). `is_me` not asserted (neither 1 nor 0). Removing GROUP BY collapse or breaking `@@SPID` comparison passes.
- tests/live.rs `open_transactions_list_a_sleeping_holder...` — `is_me = 1` for the caller's own transaction untested (only `0`); `started`, `age_s`, `last_statement` never asserted (criterion names all three). Second result set (`log_reuse_wait_desc`) checked only for column names, not that it has a row per database / non-empty values.
- tests/live.rs `index_usage_flags_a_written_never_read_index_but_not_the_primary_key` — exemption for unique indexes/constraints (`is_unique`, `is_unique_constraint`) untested; only PK is. Removing those two predicates passes. Also: never-touched index with no usage-stats row (LEFT JOIN, `updates = 0` → `unused = 0`) and heap (`'HEAP'` name) untested; the "left join" criterion edge case is not covered since the target index has a stats row from the INSERT.
- tests/live.rs `column_names` helper — indexes `rows[0]`; panics with an index error instead of a message when the script returns no rows (affects locks/open-tx/waits/index-usage failure diagnostics). Minor.
- src/diag/mod.rs unit tests — gate test (`every_bundled_script_passes_the_read_only_gate`) iterates `BUNDLED`, so the 5 new scripts are covered automatically. Good; no finding. `load(...).len() == 7` and `BUNDLED_TITLES` cover listing and ordering.

## Summary
Gate/listing criterion covered. Per-script criteria covered only at column-name level plus one behaviour each; missing-indexes (criterion-critical `create_index` composition, vacuous when empty) and waits delta-key are real gaps.

VERDICT: rework

KANBAN-DONE F-02
