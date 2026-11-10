# P-14 implement r2 — App: export menu, cell viewer, copy

Branch `kanban/P-14`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/P-14`.

## Commits

- `1c410cc` export and copy menus, export thread, cell viewer in `app/export.rs`
- `a89626e` tests
- `3abb703` doc lines

## Files

| file | change |
| --- | --- |
| `src/ui/app/export.rs` (new) | `impl App` block: `drain_exports`, `show_result_menus` (`Export ▾` / `Copy ▾`, one entry per `Format`), `apply_asks` (export beats copy), `start_export` (through the `Dialog` seam), `write_export` (thread + clone of the set, one at a time), `copy_set` (guard at `COPY_MAX_ROWS = 100_000`), `show_cell_viewer` (resizable, closable bottom panel via `show_cell`), `show_export_status`. Free: `export_name`, `save_dialog` (`rfd::FileDialog`, extension filter, `result-<n>.<ext>`), `export_outcome`, `insert_table` + `table_name` (single `SELECT … FROM x` → `x`, else `[dbo].[export]`). Types: `Export`, `Dialog` (fn-pointer seam for the save dialog). |
| `src/ui/app.rs` | fields `query_sql`, `cell: Vec<Option<Selection>>`, `export`, `export_tx/export_rx` (`std::sync::mpsc`), `dialog`, `copy_error`; `drain_exports()` and `show_cell_viewer(ui)` in the frame; `mod export;` |
| `src/ui/app/view.rs` | toolbar calls `show_result_menus`; grid selection is kept per set in `app.cell`; status line calls `show_export_status`; `selectable_labels = false` for the results panel (see open points) |
| `src/ui/app/run.rs` | `send_run` clears `cell` and `copy_error`, records `query_sql` |
| `src/ui/app/tests/export.rs` (new), `tests/mod.rs` | 13 tests, registered as `mod export;` |

No `Cargo.toml`, no `grid.rs`, no other module touched.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished dev profile` (no warnings), `526 passed; 0 failed; 4 ignored` in the lib,
integration/live `0 passed; 43 ignored`, example `2 passed`. Nothing connected to a server.

## Tests (each names the bug it catches)

`the_export_dialog_is_offered_the_set_number_and_the_format_extension` ·
`the_export_menu_lists_every_format_and_a_click_exports_through_the_dialog` (click reaches
`start_export` through the seam, never `rfd`) ·
`an_export_asked_for_in_the_same_frame_as_a_copy_wins` ·
`an_insert_names_the_table_the_query_reads` (copy path, `INSERT INTO orders` / `[dbo].[orders]` /
`Person.Person`) · `an_insert_names_the_fallback_for_any_other_query` (no query, subquery, second
FROM, `GO` batches → `[dbo].[export]`) ·
`an_export_writes_the_set_on_its_thread_and_names_the_file_in_the_status_line` (`exporting…` →
`exported 2 rows to <file>`) · `exporting_the_second_of_two_sets_writes_the_second_set` ·
`an_export_that_cannot_write_says_why` ·
`a_copy_puts_the_whole_set_on_the_clipboard_and_forgets_an_earlier_failure` ·
`a_copy_above_the_guard_asks_for_an_export_instead` ·
`a_copy_of_exactly_the_guarded_number_of_rows_still_copies` ·
`a_click_selects_the_cell_of_the_set_on_screen` (two sets, the other set keeps its own cell) ·
`the_viewer_shows_the_cell_the_grid_handed_back_and_close_forgets_it` ·
`a_new_query_forgets_the_cells_and_the_copy_failure`.

## Open points

- **Grid clicks**: `show_grid` reads a click on the row, but its cell labels are selectable and
  egui gives the click to the top-most widget — a click never reached the grid. Fixed in the app
  (`ui.style_mut().interaction.selectable_labels = false` for the results panel) instead of
  `grid.rs`, which is P-12's file. A reviewer may prefer the fix inside `grid.rs`.
- `apply_asks`, `write_export`, `copy_set` are `pub(super)` so the tests can drive them; the save
  dialog is a `Dialog` fn-pointer seam, so no test opens a native dialog. The `rfd` path itself is
  untested by construction.
- One export at a time: a second request while a thread runs is ignored and the status line stays
  on `exporting…`.
- The export status survives a new query (it names a file, not a result set); only the cells and
  the copy failure are cleared.
- Not run against a server or a real window: the viewer's resize handle and the native dialog are
  only checked by their code paths and tests.

KANBAN-DONE P-14
