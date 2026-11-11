# Q-24 review — test-coverage, round 1

Scope: `git diff build...HEAD`. `cargo test -q`: 716 passed, 0 failed (`table_tabs`: 9 passed).

## AC coverage
| AC | Test | Fails if broken |
|---|---|---|
| `OpenTable` → `open_table` + one `Execute` | `a_clicked_table_name_opens_its_own_tab_and_runs_its_query` | yes (count, SQL, title, `table`, editor) |
| bar shown; `Apply` writes SQL + runs | `apply_turns_the_chips_into_the_query_and_writes_it_into_the_editor`, `typing_over_…` (bar present) | yes |
| refused `predicate()` → message, nothing sent | `a_filter_value_the_query_refuses_says_so_and_sends_nothing` | yes |
| `FilterColumn` → `Filter::new`, focus, nothing sent | `a_header_filter_chip_takes_the_keyboard_and_runs_nothing` + focus exercised by `chip_typed` | yes |
| `FilterValue` → `Filter::on_value`, runs at once | `a_cell_filter_goes_in_and_runs_at_once`, `a_filter_on_a_null_cell_asks_for_null` | yes |
| `Sort` → `ORDER BY [c];` then `DESC;` | `a_header_click_sorts_the_query_ascending_then_descending` | yes |
| grid `filterable` + sorted column from `order` | menu tests (filterable), sort test line 293 (arrow) | yes |

## Findings (non-blocking)
- `src/ui/app/view.rs:401-415` — the bar's `Remove(index)` and `Clear` handling (drop the filter, re-run) has no app-level test; `filter_bar.rs` tests only prove the bar emits the actions. A `Clear` that forgets `run_table_query`, or a `Remove` dropping the wrong index, leaves stale rows on screen and passes. Add one test: two chips, remove the first → `Execute` holds only the second's `WHERE`; `Clear` → `Execute` of `TABLE_SQL`.
- `src/ui/app/run.rs` `add_value_filter` / `view.rs` `FilterValue { exclude }` — only `Filter on this value` is driven; `Exclude this value` is not. A dispatch that hard-codes or drops `exclude` sends `=` instead of `<>` unnoticed. One test clicking `Exclude this value` and asserting the `<>` SQL catches it.
- `src/ui/app/tests/table_tabs.rs:303-318` — `the_grid_marks_the_column_its_table_query_sorts_on` duplicates the sort test: line 293 already locates the header by `"{SORT_ASCENDING} qty"` and fails without the arrow. Drop it, or make it test what the other does not (e.g. arrow follows `DESC` after the second click).
- `src/ui/app/tests/table_tabs.rs:227-231` — asserts the private `filter_focus` field; the focus behaviour is already proven by `chip_typed` typing into the box without clicking it. The assertion pins the mechanism, not the behaviour; drop it.

VERDICT: accept
KANBAN-DONE Q-24
