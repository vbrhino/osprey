# P-14 implement — round 1

Only `src/ui/app.rs` touched (+562 / −8). Commit `3e60c3f`, not pushed.

## What changed

**Toolbar** (`show_results`): `Export ▾` and `Copy ▾` menu buttons next to the result tabs, one entry
per `Format::ALL`. The entry clicked is collected during the frame and carried out after it
(`start_export` / `copy_set`), so no export runs while the toolbar is being laid out.

**Export** (`start_export` → `write_export` → `export_outcome`): `rfd::FileDialog` with
`add_filter(format.label(), &[format.extension()])` and `set_file_name("result-<n>.<ext>")`. The write
runs on a `std::thread` holding a clone of the set, through a `BufWriter`, and reports an `Export`
(`Running` / `Done { rows, path }` / `Failed`) on a `std::sync::mpsc` channel the app drains every
frame (`drain_exports`, called from `eframe::App::ui`); the thread asks for a repaint, so the answer
shows without input. Status line: `exporting…` → `exported N rows to <file>`, or
`export failed: <file>: <error>` in red.

**Copy** (`copy_set`): whole set in the chosen format through `model::export::export` into
`ctx.copy_text`. Above `COPY_MAX_ROWS` (100 000) nothing is attempted and the status line says
`<n> rows is more than the clipboard takes: export the set instead`.

**Cell viewer** (`show_cell_viewer`): `egui::Panel::bottom("cell viewer")`, resizable,
`default_size(180)`, drawn between the status panel and the rest so it sits above the status line.
Row number, `Close`, then `cell_view::show_cell(column, value)`. Selection lives in
`App::cell: Vec<Option<Selection>>`, one per result set index: `show_results` passes the set's
selection into `show_grid` and stores what comes back (the grid drops one that is out of range), and
`send_run` clears the list when a new query starts.

**INSERT table** (`insert_table` + `qualified_name`): `[dbo].[export]` unless the script is one batch
whose first token is `SELECT` with exactly one `FROM` followed by `x`, `s.t` or `[s].[t]` — then that
name, written as the script writes it. The name comes from `App::query_sql`, the script the sets on
screen came from, not from the editor buffer.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt`: no changes; `cargo fmt --check` clean.
- `cargo clippy --all-targets -- -D warnings`: clean. No `#[allow(..)]`, no `unwrap`/`expect` outside
  tests, no `Cargo.toml` change.
- `cargo test -q`: `329 passed; 0 failed; 3 ignored` (lib, 10 of them `ui::app::`), 2 passed (example),
  39 ignored (`tests/live.rs`, never run — nothing connected to port 1433).

## Mutation check of the new tests

Each mutation failed the named test and nothing else, then was reverted:

| mutation | test that failed |
|---|---|
| second `FROM` no longer ambiguous | `an_insert_export_names_the_fallback_for_any_other_query` |
| no "first token is SELECT" check | `an_insert_export_names_the_fallback_for_any_other_query` |
| `qualified_name` takes the first part only | `an_insert_export_names_the_table_a_single_select_reads` |
| copy guard removed | `a_copy_above_the_guard_asks_for_an_export_instead` |
| `send_run` keeps the cells of the query it replaces | `each_set_keeps_its_own_cell_and_a_new_query_forgets_them` |
| `Close` does nothing | `the_viewer_shows_the_cell_the_grid_handed_back_and_close_forgets_it` |
| grid called with `None` instead of the set's selection | `the_viewer_shows_the_cell_the_grid_handed_back_and_close_forgets_it` |
| `Export::Done { rows: 0 }` | `an_export_writes_the_set_on_its_thread_and_reports_the_file` |
| export answers never taken from the channel | `an_export_writes_the_set_on_its_thread_and_reports_the_file` |
| Copy menu lists one format | `the_copy_menu_lists_every_format_and_copies_the_one_clicked` |
| copy writes `Some(0..1)` | `a_copy_puts_the_whole_set_on_the_clipboard` |
| viewer draws the column label instead of `show_cell` | `the_viewer_shows_the_cell_the_grid_handed_back_and_close_forgets_it` |

## Left open

- **Grid clicks.** The viewer test drives `App::cell` instead of clicking a grid cell: in this
  headless harness an `egui_extras` cell with `TableBuilder::sense(Sense::click())` never receives a
  click (`hovered`/`clicked` stay false for one-frame and split press/release alike, while a
  `ui.button` in the same cell does get clicked). That is P-12's `show_grid`, not this card — worth a
  look by hand in the running app. The app side of the round-trip (selection in, selection back,
  out-of-range dropped) is covered.
- The `drain_exports()` call in `eframe::App::ui` is not covered by a test: no test can build an
  `eframe::Frame`. The drain itself and the status text are.
- A cancelled save dialog leaves the status line where it was — no export was asked for, so nothing
  is shown.
- `Export`/`copy_error` are not cleared by a new query: the line keeps naming the last export of the
  session until a newer one replaces it.

KANBAN-DONE P-14
