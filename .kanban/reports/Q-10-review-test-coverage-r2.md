# Q-10 review — test-coverage, round 2

fmt, clippy -D warnings, cargo test: green (664 passed).

Round-1 findings:

- schema/database identity — fixed: `a_table_of_another_schema_or_database_opens_its_own_tab` opens `sales.orders`, `hr.orders`, `other.sales.orders`, then `sales.orders` again; asserts indices, tab count and titles. Dropping a `same_table` field comparison fails it.
- free tab reuse — fixed: `a_free_tab_titled_and_filled_like_a_table_is_not_reused_for_it` (title and SQL equal, `table: None`) gets a new tab and is left untouched.
- SQL-edit strength — fixed: the edit test now covers restored SQL (stays `Some`) and a trailing-space edit (becomes `None`).
- `start` scope — fixed: a second tab keeps its `order` after `start` on the first.
- `sync_table` wiring (AC4 "after a frame"): out of this card's scope, left as noted in round 1; not a defect.

New defects from the fixes: none.

VERDICT: accept
KANBAN-DONE Q-10
