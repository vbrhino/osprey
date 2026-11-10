# Q-08 review r1 — test-coverage

Suite green (645 passed). Every AC has a test; gaps are edge cases.

## Findings

- src/sql/table_query.rs:440-452 — `order_cycles_per_column` never switches columns from a *descending* state. The only switch is asc(naam) → id, which yields asc even if the code inherited the old direction (the test's own comment claims it guards that). Bug `Some((column, *descending))` for another column passes. Add: naam asc → desc, then `cycle_order("id")` → `Some(("id", false))`.
- src/sql/table_query.rs:387-402 — null ops are tested only with a non-empty leftover value. The real `on_value(.., None, ..)` path leaves the value empty; a refactor that checks `value.is_empty()` before the null-op branch (→ `Ok(None)`, filter silently dropped) passes. Add: `on_value("c","varchar",None,false)` with empty value → `[c] IS NULL`, and in a `TableQuery` → `WHERE [c] IS NULL`; same for IsNotNull.
- src/sql/table_query.rs:365-373 — Bit test never asserts `0` is accepted (only default `1`, refusals `2`/`true`). A guard `"1"` only passes. Add `value = "0"` → `[actief] = 0`.
- src/sql/table_query.rs:322-334 — Date value without apostrophe (`2026-01-01` → `[d] >= '2026-01-01'`, plain `'`, not `N'`) is never asserted; only the doubled-quote variant. A bug switching Date to national `N'…'` literal would pass. Add the plain AC example.
- src/sql/table_query.rs:274-291 — a failing filter among valid/empty ones is only tested as the sole filter (lines 357-360). A bug that skips errors of filters sitting after an empty one is unlikely but untested; low priority. Fold into the mixed-filters case: add a bad Number filter after valid ones → `sql()` is Err.

No test is redundant; `is_number` is tested through `predicate` (not directly), which is fine.

VERDICT: accept

KANBAN-DONE Q-08
