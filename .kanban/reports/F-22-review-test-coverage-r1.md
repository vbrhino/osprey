# F-22 review: test-coverage (r1)

Findings:

1. src/ui/app/tests/follow.rs (whole file) — the PK side, `Referencing rows` from `details.referenced_by`, has no app-level test. Every test uses `references` only. — A bug there (pairs swapped, wrong label, wrong target schema/table, `referenced_by` not iterated) goes unnoticed. This is half the card scope. Add: a tab whose details hold `referenced_by`, right-click a PK cell, click `Referencing rows: <tbl>`, assert the child tab, its chips on the child column, and the SQL.

2. tests/live.rs:~2960 — the live test only asserts `parent.referenced_by[0].table`, not its `pairs`. It does not check which column is "here" and which is "there" for the reverse direction. — A swapped pair order in the catalog query for `referenced_by` passes. Assert `pairs` of both directions, and ideally run the reverse query (child rows for parent 1,2).

3. tests/live.rs:~2945 — the acceptance criterion "the new tab shows its chips; works across schemas (live test)" is covered only through hand-built `TableQuery`/`Filter` and a hardcoded type "int". The live test does not go through `follows_of`/`follow_link`, so it does not test chips or the type name taken from the real result set. — The live test restates the unit logic; it catches little beyond the catalog schema name. Acceptable only if finding 2 is fixed or `follows_of` is fed the live details.

4. src/ui/app/follow.rs:46-70 (`add`) — untested branches:
   - a set missing one column of the key gives no entry (partial composite key);
   - column match is case-insensitive;
   - duplicate label gets `(key name)` appended;
   - `follows_of` returns nothing when details are not Ready, the tab is not a table tab, or the slot is not `Set`.
   — each is a plausible regression (a partial-key entry would filter on a column that is not there). Add a pure unit test on `follows_of`; the branches are cheap to assert.

5. src/ui/app/tests/follow.rs:35-52 — test 1 asserts `filters.len() == 2` but not the chips' columns/values. The SQL check covers the query, not that the tab's `filters` (the chips) match it. — chips could drift from the query unnoticed. Assert `table.filters` columns/values.

6. src/ui/grid.rs:1006 — the grid test never right-clicks a column outside `cols`, so `entry.cols.contains(&col)` is untested. — an entry showing in every column's menu passes. Add a one-column-outside case.

VERDICT: rework
KANBAN-DONE F-22
