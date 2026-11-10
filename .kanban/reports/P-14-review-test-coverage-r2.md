# P-14 review r2 — test-coverage

fmt, clippy, tests: green.

## r1 status
1. fixed — `export_name` extracted (src/ui/app/export.rs:216), tested for set 2 × `Format::ALL`.
2. fixed — export menu test lists every format, clicks through the seam, checks the written file; `apply_asks` test pins Export over Copy.
3. NOT fixed — INSERT is tested through `copy_of` only (tests/export.rs `an_insert_names_the_table_the_query_reads`, `an_insert_names_the_fallback…`). `write_export` (export.rs:~113) is only run with CSV; passing `EXPORT_TABLE` or `""` instead of `insert_table(query_sql)` there passes every test. AC 5 "tested" for the export path is open.
4. fixed — boundary `COPY_MAX_ROWS` test; `copy_error` cleared after a good copy.
5. mostly NOT fixed — only subquery / second-FROM / INSERT-first / GO / no-SQL are covered. Still unpinned and each a real bug class in `insert_table`/`table_name` (export.rs:264-330): dangling dot `SELECT * FROM [s].` (must fall back, not name `[s].`), trailing `SELECT * FROM`, alias `FROM x a` / `FROM x AS a`, `FROM #tmp`, `FROM 'from y'` string/comment, `WITH … SELECT`. Add at least dangling dot, trailing FROM, alias and string/comment to the fallback/name tables.
6. fixed (click test `a_click_selects_the_cell_of_the_set_on_screen`, uses set index 1). The viewer test still bundles show/close/out-of-range; taste, accept.
7. fixed — `exporting_the_second_of_two_sets_writes_the_second_set`.
8. not fixed — last answer wins in `drain_exports`; low priority, accept.
9. not fixed — red colour of Failed/`copy_error`; accept.

## Findings
- tests/export.rs — INSERT never goes through `write_export` — a wrong table on the file path ships unnoticed. Add `write_export(…, Format::Insert, …)` with `query_sql = "SELECT * FROM orders"` asserting `INSERT INTO orders (` in the file, and with no query asserting `[dbo].[export]`.
- tests/export.rs `an_insert_names_the_fallback_for_any_other_query` / `…table_the_query_reads` — `table_name` edge cases (dangling dot, trailing FROM, alias, string/comment) unpinned — the name/fallback rule can regress without a failure.

VERDICT: rework

KANBAN-DONE P-14
