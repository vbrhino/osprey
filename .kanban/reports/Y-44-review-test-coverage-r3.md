# Y-44 review r3 — test-coverage

Changed since r2: `src/ui/app/tests/table_tabs.rs` (new test) and `.kanban/architecture.md` (docs). No production code changed. `cargo test -q table_tabs`: 10 passed.

## r2 open finding

1. Non-index tab stays raw: fixed. `a_table_tab_draws_its_json_cell_as_text_and_its_id_column_as_a_value` opens a table tab through `show_results`.
   - A `nvarchar` cell holding `[{"a":1}]` is drawn raw and not as `1 a`. That fails if `documents` is true on the table tab.
   - Its `_id` column is drawn in the same colour as the neighbouring value, not weak. That fails if `weak_column` ignores the tab source.
   - It also covers the `_ => None` arm of `weak_column`.

No new defects from the fix.

VERDICT: accept

KANBAN-DONE Y-44
