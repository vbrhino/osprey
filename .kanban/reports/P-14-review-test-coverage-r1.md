# P-14 review r1 — test-coverage

fmt, clippy, tests: green.

## Findings

1. src/ui/app.rs `start_export` — the name `result-<n>.<ext>` (AC 2) is built inline, only inside the dialog call, and has no test. `index + 1` → `index`, or a wrong extension, passes every test. Extract a pure `export_name(index, format)` and test it for set 2 and every `Format::ALL`.

2. src/ui/app.rs `show_results` — the Export menu has no test; only Copy does. AC 1 says "one entry per Format" for both. A missing `ui.close()`, an Export menu that fires the copy, or `asked_export` never dispatched all pass. A menu-open test, like the Copy one, can assert the entries and that a click reaches `start_export`; the dialog stays out of reach, so a seam may be needed. At minimum assert the Export entries are listed, and that Export wins over Copy in the `match (asked_export, asked_copy)`.

3. src/ui/app.rs, tests — INSERT never reaches the writer. `an_export_writes_the_set_on_its_thread…` and `a_copy_puts_the_whole_set…` use CSV only. `write_export` and `copy_set` pass `insert_table(query_sql)` to `export`; passing `EXPORT_TABLE`, or an empty `query_sql`, would go unnoticed. Add one test per path with `Format::Insert` and `query_sql = "SELECT * FROM orders"`, asserting `INSERT INTO orders`, plus one with no query asserting `[dbo].[export]` (AC 5 "tested", end to end).

4. src/ui/app.rs `a_copy_above_the_guard…` — only `COPY_MAX_ROWS + 1` is tested. `>` → `>=` (an off-by-one on the guard, AC 3) passes. Add a case at exactly `COPY_MAX_ROWS` that copies. Also assert `copy_error` clears after a later successful copy (`self.copy_error = None` is untested; a stale red error would stay).

5. src/ui/app.rs `an_insert_export_names_the_table_a_single_select_reads` — the JOIN case claims "hints and all" but has no hint. `FROM x a, y` (comma join, returns `x` today) is also unpinned, so the best-effort contract is unclear. Missing edge cases that guard against real bugs:
   - `SELECT * FROM x UNION SELECT * FROM y` (second FROM → fallback)
   - `WITH c AS (…) SELECT * FROM c` (first token is `WITH` → fallback)
   - `FROM x AS a` and `FROM x a`
   - `FROM #tmp` and `FROM @t`, which the lexer types as Word and Variable
   - `FROM` inside a string or comment (`SELECT 'from y' FROM x`)
   - `SELECT * FROM ` (trailing, nothing after FROM)
   - `FROM [s].` (dangling dot, the `parts.len() % 2` rule)
   Without these, the even/odd rule and the "second FROM" rule are only covered through subquery cases. Fix the misleading assertion message too.

6. src/ui/app.rs `the_viewer_shows_the_cell_the_grid_handed_back…` — the "grid hands the selection back" step feeds a pre-set `app.cell` into `show_results` with no pointer input and asserts it is unchanged. It would pass if `show_grid` returned the selection untouched, and if `show_results` wrote `self.cell[index]` from the wrong index. It does not show that a click on a grid cell reaches `app.cell`. Click a cell (there is a `press_and_release` helper) and assert `app.cell[0]`; use a second set to prove the index. The test also bundles four behaviours (show, close, handback, out-of-range drop), so one failure hides the rest; split it.

7. src/ui/app.rs `write_export` — exporting a non-first set (`index = 1`) is never tested, so a bug that always exports set 0 passes, and so does a wrong `result-<n>`. Use two distinct sets and export index 1.

8. src/ui/app.rs `drain_exports` — "the last answer is the one the status line shows" is untested. Two sends before one drain, asserting the second wins, would catch `Running` overwriting a finished `Done` from a stale-order bug. Low priority.

9. src/ui/app.rs `show_status` — the red colour for `Export::Failed` and `copy_error` (as against a plain label for Done/Running) is untested. Cheap to cover if the existing helpers expose colour; otherwise accept.

## Not findings
`show_*` drawing, `rfd` dialog call, and thread spawn/repaint are exempt or unreachable in a test.

VERDICT: rework

KANBAN-DONE P-14
