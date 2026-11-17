# Y-46 — implement report (round 1)

## What landed

**Store (migration 11)**
- `src/store/db.rs` — migration 11: `index_views (server_name, index_name, view_json, updated_at)`,
  PK `(server_name, index_name)`. Version assertions in the existing migration tests moved 10 → 11;
  new test `a_version_ten_file_gains_index_views_and_keeps_its_rows`.
- `src/store/views.rs` (new) — `Store::index_view`, `Store::set_index_view` (upsert, stamps
  `updated_at`), `Store::clear_index_view`. A row whose JSON this build cannot read reads as `None`
  (the index opens as one nobody changed) instead of failing the tab.
- `src/store/mod.rs` — `pub mod views;`.

**The view as data**
- `src/es/index_query.rs` — `IndexView { columns, hidden, filters, types, order }` with `IndexView::of`
  (from an `IndexQuery` + the tab's column layout + the mapping types of the named fields), `json()`
  and `parse()`. `types` carries the ES mapping type of every field a chip or the order names, so a
  reopened index types its restored chips before the cluster answers (without it the first request of
  a reopened index fails with "… is not available for type "). `IndexQuery` itself is untouched — its
  fixed signature stands.

**The app**
- `src/ui/app/views.rs` (new) — `Layout` (drawn fields + hidden), `drawn_columns` (layout → column
  indices into the set), `IndexViews` (per-tab layout, per-tab saved-view types, what the store holds,
  what it is owed), and the App methods: `load_index_view` (restore on open), `mark_index_view`,
  `save_index_views_when_due` (debounced 1 s, wakes the window with `request_repaint_after`, one write
  per changed cluster+index), `show_index_view_menu` (the `view` menu: a tick per field, `Move up` /
  `Move down`, `Reset view`), `hide_index_column`, `reset_index_view`.
- `src/ui/app.rs` — fields `index_views`, `index_view_error`; `mod views;`; the debounced write ticks
  in `ui()` next to `save_tabs_when_due`.
- `src/ui/app/panels.rs` — `open_index_tab` restores the saved view when the tab is newly opened (an
  already-open index tab keeps its own search, as before).
- `src/ui/app/search.rs` — `active_types` starts from the saved view's types; `IndexFields::learnt`
  accessor; a run of an index search marks the view as owed.
- `src/ui/app/view.rs` — the `view` menu in the results bar (index tabs only); the grid gets
  `columns`/`hidable`; `GridAction::HideColumn` → `hide_index_column`; `index_view_error` joins the
  status line where the favourites say theirs.

**The grid**
- `src/ui/grid.rs` — `GridView::columns` (the columns to draw, in the order to draw them) and
  `GridView::hidable`; `GridAction::HideColumn` and `Hide column` in the header menu. Widths stay
  per column of the set; the layout is applied to the virtualised column range, the resize handles,
  the scroll-to-cell and the arrow-key column moves (an arrow now moves to the neighbour **on
  screen**). Copy, export and the document pane still read the whole set, so a hidden field stays in
  `Copy as JSON`.
- `src/ui/tabs.rs` — `Tabs::has_index` (whether an index tab is already open).

**Tests**
- `src/store/views.rs` — round-trip (columns, hidden, chip, order, `updated_at`); per cluster+index
  keying and overwrite; unreadable JSON reads as `None` and a clear takes only its own row.
- `src/store/db.rs` — migration on a version-ten file: table appears, old rows kept, view saved and
  read back.
- `src/ui/grid.rs` — a layout draws its columns hidden and reordered and a header click still names
  its own column; `Hide column` is offered for the clicked header only when the tab can hide columns.
- `src/ui/app/tests/index_views.rs` (new) — hide `customer_id` + `status = paid`, close and reopen:
  chip back, search runs with the term, field still hidden; the moved field reopens in its place;
  `Reset view` draws every field, clears the tab and deletes the row; a store that refuses the write
  says so in the status line and the tab keeps hiding and searching.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
green: 1981 lib tests, plus the integration suites (3, 1, 4, 2, 7, 16) — 0 failures.

Live suites (test servers up):
```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live_es -- --ignored --test-threads=1     # 23 green
cargo test --test live  -- --ignored --test-threads=1       # 108 green (run at the grid/store commit;
                                                            # later commits touched only ui/app + tests)
```
The release-only sort perf test was not run (debug build); untouched.

## Commits (branch `kanban/Y-46`, not pushed)

- `28c9c34` index_views table, store read/write/reset, the view as JSON
- `a103c76` the index tab keeps its columns, chips and order; the store write is debounced
- `61c003a` kittest for the kept view, the reset and a store that refuses; grid layout tests
- `53a024e` every changed index tab is owed its own write, and the window wakes for it

## Open points / deviations from the brief

- **Boundaries**: the brief lists `src/store/*`, `src/es/index_query.rs`, `src/ui/app/*`, tests.
  Hiding and reordering a column cannot be done without the grid, so `src/ui/grid.rs` gained
  `GridView::columns` / `hidable` and the `Hide column` menu entry, and `src/ui/tabs.rs` gained the
  five-line `Tabs::has_index`. Both are additive; no existing signature changed.
- **Brief pointer**: the brief calls `.kanban/architecture.md` §"Object tree views" binding; that
  section is the tree-views design (migration 9). This card's own design pointer is §"Middle panel"
  ("Columns, filters and sort are kept per index in the store (`index_views`)"), which is what was
  implemented; the migration number follows that section's numbering (9 recent_objects, 10 Pulsar
  profile columns → 11 index_views).
- **architecture.md** §"Local store" table does not list `index_views` yet — the design doc is the
  overseer's; a row `index_views (v11) | server_name, index_name, view_json, updated_at | (server_name, index_name)`
  would keep it true.
- **Not covered**: an empty chip added by `Filter on column` but never applied is not saved (only a
  run or a column change marks the view); closing a tab leaves its layout entry in the app's map
  (tab ids are never reused, so it is a bounded per-session map, like `refreshes`); deleting a profile
  leaves its cluster's view rows.
- Column order is changed in the `view` menu (checkbox + `Move up` / `Move down` per field); there is
  no header drag.

KANBAN-DONE Y-46
