# N-20 implement — r1

Branch `N-20`, commit `2ab631c` — `N-20: App: explorer and history panels`.

## Changed files

- `src/ui/app.rs` (only file touched, per the brief's boundary) — 732 insertions, 8 deletions.

## What was wired

**State** — `App` gains `explorer: Explorer`, `history: HistoryPanel`,
`favorites: BTreeMap<String, Vec<TableRef>>`, plus two status-line fields `use_error` and
`favorites_error` (`history_error` is reused for the log's own read/write failures). Constants
`HISTORY_LIMIT = 500`, `EXPLORER_WIDTH = 260.0`, `HISTORY_WIDTH = 320.0`.

**Event routing** (`drain_events`) — `explorer.apply(&event)` gets first refusal and its answered
events never reach the session. Then:

- `Connected` → `profiles.set_error(None)`, `use_error` cleared, `explorer.reset()`,
  `request_databases()` (`explorer.request(Node::Databases)` → worker).
- `Disconnected` → as before plus `explorer.reset()`.
- `ContextChanged(key)` → `use_error` cleared, `reload_history(key)` (panel's own filter, limit
  500), `reload_favorites(&key.server_name)`.
- `UseFailed { database, message }` → `use_error = "cannot use {database}: {message}"`, drawn in
  the status line with `error_fg_color`.

**Explorer actions** — `Send(cmd)` → worker; `InsertSql(sql)` → `editor.set_text`;
`ToggleFavorite { database, table }` → `set_favorite_table` for
`DbKey { server_name: <connected server>, database: <the tree's database> }` (toggled against the
cached favorites), then `favorite_tables(server_name)` reload.

**History actions** — `Load` → editor; `Run` → editor + `run`; `SetFavorite`/`Delete` → store then
reload of the current key; `FilterChanged` → reload with the panel's filter.

**Layout** (`show_panels`, called between the status panel and the editor panel): top connection,
bottom status, `Panel::left("explorer").resizable(true).default_size(260)`,
`Panel::right("history").resizable(true).default_size(320)`, then the editor top panel and the
central results. Both panels are drawn only while `session.server` is `Some`.

Note: egui 0.37 has no `SidePanel` — the card's "left/right SidePanel" is `egui::Panel::left/right`
with `resizable(true)` and `default_size(..)`; that is what the code uses.

## Tests

11 new tests in `#[cfg(test)] mod tests`, each with the bug it catches above it:

`an_explored_answer_fills_the_tree_and_leaves_the_session_alone`,
`a_new_connection_starts_the_tree_over_and_a_disconnect_emptyies_it`,
`a_context_change_reloads_the_log_for_the_new_database`,
`a_context_change_brings_back_the_starred_tables_of_the_server`,
`starring_a_table_writes_it_under_the_connected_server_and_shows_it_again`,
`a_failed_database_switch_shows_in_the_status_line_in_red`,
`the_panels_belong_to_the_connection_and_take_their_widths`,
`a_history_row_loads_its_sql_and_a_double_click_runs_it`,
`starring_or_deleting_a_history_entry_writes_the_store_and_redraws_the_list`,
`typing_in_the_history_filter_narrows_the_list` (drives a real click + typed text through egui),
`a_panel_that_cannot_reach_the_store_says_so_in_the_status_line`.

Test helpers added: `colored` (text + its laid-out colour), `middle_width` (px left for the editor
after both panels), `frame`/`window_input`/`text_rect`/`click_at` (multi-frame egui input),
`item`, `connect_to`, `sent_explore`, `names`; `texts` now shares `text_of` with `frame`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `cargo test -q` → lib 238 passed / 0 failed / 3 ignored,
examples 2 passed, `tests/live.rs` 22 ignored. The lib suite was run 3× in a row with identical
results (no order-dependent flakiness; the new tests touch no shared keychain statics).

## Left open

- Nothing outside `src/ui/app.rs` was touched; no public signature changed.
- The history list is read on context change, filter change and after a star/delete — not after a
  run, per the architecture's "history and favorites load on context change or filter change, never
  per frame". A query just run therefore appears in the panel at the next context/filter change.
- `history_error` is sticky (as `store_error` was before it): a later successful read does not
  clear an earlier "history is not shown". `favorites_error` and `use_error` are cleared when the
  action that failed succeeds later.

KANBAN-DONE N-20
