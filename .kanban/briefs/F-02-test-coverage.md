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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
