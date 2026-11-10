# Q-09 — implement r1

Branch `kanban/Q-09`, commit `fb8c381`.

## Changed

| File | What |
|---|---|
| `src/ui/grid.rs` | `GridView { order, sorted, filterable }`, `GridAction { Sort, FilterColumn, FilterValue }`, new `show_grid(…, view) -> (Option<Selection>, Option<GridAction>)`. Display row `i` draws source row `order[i]` (`display_rows` clamps the drawn rows to `order.len()`; `source_row` maps a display row); row numbers show the display position. Headers are frameless `egui::Button`s filling the cell: click → `Sort(col)`, sorted column prefixed with `icons::SORT_ASCENDING` / `SORT_DESCENDING`. With `filterable`: header menu `Filter on column` → `FilterColumn(col)`, cell menu `Filter on this value` / `Exclude this value` → `FilterValue { col, row: <source row>, exclude }`; without it neither menu is built. Ctrl+C / Ctrl+Shift+C read the source row under the display row. `row_tsv` unchanged in signature, passes `order: None` to `export`. |
| `src/model/export.rs` | `export(rs, rows, order, format, table, out)`: `rows` counts display rows, clamped to `order.len()`; new private `source_rows` yields the source rows, writers take `impl Iterator<Item = usize>` instead of a `Range`. The JSON separator now follows the position in the output (`enumerate`) instead of `row > first`, which would have glued two objects together for a permuted order. |
| `src/ui/app/view.rs` | compile fix: passes `GridView { order: None, sorted: None, filterable: false }`, stores the returned selection, ignores the action. |
| `src/ui/app/export.rs` | compile fix: `None` order in the two `export` calls. |

## Tests

`src/model/export.rs`: `an_order_writes_the_rows_in_display_order` (CSV order, display-row counting, clamp past the end of the order, JSON commas).

`src/ui/grid.rs` (new): `an_order_draws_the_source_rows_in_display_order`, `copy_under_an_order_takes_the_source_row_under_the_display_row`, `a_header_click_asks_to_sort_that_column`, `the_sorted_header_shows_which_way_it_is_sorted`, `a_cell_menu_filters_on_the_value_under_the_pointer`, `without_filterable_no_menu_offers_filtering`. The frame helper now also returns what the grid asked for and what it painted (text + position), so clicks are aimed at real widgets. All pre-existing grid and export tests are unchanged in what they assert and run with `order: None`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt no changes, clippy no warnings, `cargo test -q` 655 passed / 0 failed (5 ignored in lib, 43 ignored in `tests/live.rs`, 2 example tests passed).

## Notes / open

- `show_grid` sets `interaction.selectable_labels = false` for its own subtree: a selectable label swallows the right-click the cell needs for its menu (the app already did this in `view.rs`; that line is now redundant but left alone as out of scope).
- Contract stated in `GridView::order`: `order` is a permutation of the rows of the set. The row count is clamped to `order.len()`, but `order[i]` is indexed directly — an entry naming a row the set does not have panics, as `ResultSet::cell` already does for an out-of-range row.
- Nothing consumes `GridAction` yet: `src/ui/app/*` ignores it (Q-24 table tabs, Q-25 local sort). `Tab.order` and the filter bar are those cards' artifacts.

KANBAN-DONE Q-09
