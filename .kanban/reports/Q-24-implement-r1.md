# Q-24 — implement report (round 1)

Branch `kanban/Q-24`, commits `04b8955` (wiring) and `b617b7b` (tests).

## What changed

| File | Change |
|---|---|
| `src/ui/app.rs` | two fields on `App`: `filter_focus: Option<usize>` (the chip whose value box takes the keyboard) and `editor_text: String` (the buffer of the tab on screen as of the last frame). No methods added here. |
| `src/ui/app/panels.rs` | `ExplorerAction::OpenTable` → `open_table_tab`: `tabs.open_table(profile_id, TableQuery::new(db, schema, name))` then `run_table_query()` (the normal run gate). `select_top_sql` no longer used here. |
| `src/ui/app/run.rs` | `run_table_query` (regenerates the table's SQL into the editor and runs it; a `predicate()` refusal goes to `run_error` and sends nothing), `sort_table_tab` (`cycle_order` + re-run), `add_column_filter` (`Filter::new` + `filter_focus`, sends nothing), `add_value_filter` (`Filter::on_value` from the cell + run at once). |
| `src/ui/app/view.rs` | `show_results` now calls `sync_table_tab` and `show_table_filter_bar`; `show_table_filter_bar` draws `show_filter_bar` above the grid and carries Apply / Remove / Clear; `show_slot` hands the grid `sorted` (from `TableQuery.order`, matched case-insensitively against the set's columns) and `filterable` (a tab with a table), and routes the returned `GridAction` through `apply_grid_action`; `column_of` / `cell_of` read the column name, server type and cell value the chip needs. |
| `src/ui/app/tests/table_tabs.rs` | new: 9 tests through the real UI (tree click, header/cell context menus, typed chip value, Apply, header clicks). |
| `src/ui/app/tests/panels.rs` | dropped `a_clicked_table_name_lands_its_select_in_the_editor`: the click no longer lands in the editor, and the new file covers it. |

## Acceptance criteria

- `OpenTable` → own tab + one `Execute` with `SELECT TOP (1000) * FROM [reporting].[dbo].[Invoice];` — `a_clicked_table_name_opens_its_own_tab_and_runs_its_query`.
- filter bar on a table tab, Apply regenerates the SQL into the editor and runs — `apply_turns_the_chips_into_the_query_and_writes_it_into_the_editor`; refused value (`qty = abc`) says `filter on qty: abc is not a number` in the status line and sends nothing — `a_filter_value_the_query_refuses_says_so_and_sends_nothing`.
- `FilterColumn` adds `Filter::new("qty","int")`, sets `filter_focus = Some(0)`, sends nothing — `a_header_filter_chip_takes_the_keyboard_and_runs_nothing`; `FilterValue` adds `Filter::on_value(..)` and runs at once — `a_cell_filter_goes_in_and_runs_at_once`, plus `a_filter_on_a_null_cell_asks_for_null` (`IS NULL`, not `= N''`).
- `Sort(col)` re-runs: `… ORDER BY [qty];` then `… ORDER BY [qty] DESC;` — `a_header_click_sorts_the_query_ascending_then_descending`.
- grid is `filterable` and marks the sorted column — `the_grid_marks_the_column_its_table_query_sorts_on` (and the menu tests fail when `filterable` is turned off).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: `cargo fmt --check` clean, clippy clean with `-D warnings`, `716 passed; 0 failed; 5 ignored` (lib), integration suites green. Mutation checks: `filterable: false` / `sorted: None` fails 8 of the 9 tests, dropping the run from `open_table_tab` fails the first, dropping `sync_table_tab` fails the hand-edit test.

## Decisions and open points

- **Remove and Clear also re-run.** The card only names Apply; leaving the removed chips out of the running query would show rows that no longer match the bar. One action per frame (`show_filter_bar` returns the first).
- **`Tab::sync_table` is guarded by `App::editor_text`.** Calling it every frame unconditionally drops the table tab the moment a value is typed into a chip: the chip changes `TableQuery::sql()` while the editor still holds the SQL from before, so the tab looked hand-edited and its bar vanished mid-typing. The app now only syncs when the buffer itself changed since the last frame (reset when the tab changes). Worth a look in review: it is app-side state mirroring the buffer.
- **Re-clicking a table in the tree** focuses its tab and re-runs that tab's current query (filters and order kept), through the run gate; a running query is refused with the usual status line.
- **`GridView::order` stays `None`** and `Sort` on a free query tab does nothing: the local permutation is Q-25.
- Nothing outside `src/ui/app/**` was touched; no new public items, no new dependencies.

KANBAN-DONE Q-24
