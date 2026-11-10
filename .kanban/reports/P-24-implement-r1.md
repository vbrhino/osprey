# P-24 — implement report (r1)

Branch `kanban/P-24`, commit `58dd24e` — "P-24: App: tabs own the results; restore tabs on start".

## What changed

### `src/ui/session.rs`
- `Session` no longer holds result sets: `sets` is gone, and with it `set_at`/`add_rows`. It keeps
  `server`, `context`, `query_id`, `status`, `connect_error`.
- `apply`: `Rows` only adds the chunk's rows to the running count; `ResultStarted` is a no-op
  (routed with the events the app answers itself).
- Tests: the two tests that only checked set placement (`result_started_creates_the_set_at_its_index`,
  `rows_at_a_fresh_set_index_bring_their_own_columns`) are gone — that behaviour now lives in the app
  and is tested there. The rest assert the row count instead of the sets
  (`start_query_returns_a_new_id_and_starts_the_row_count_over`,
  `rows_count_towards_the_running_query_whatever_their_set`,
  `query_failed_reports_why_the_query_died`, …). The ignored 4 GiB capacity test moved to the app.

### `src/ui/app.rs`
- `App` owns `tabs: Tabs` instead of one `editor`; `plans` moved into the tab.
- `drain_events` routes `ResultStarted`/`Rows` to `tabs.running(query_id)` (`streaming()` also drops
  them once the tab gave up on the query); `Plan` to the tab that asked; `QueryDone`/`QueryFailed`
  end the query in that tab (`finish_tab`) and `tabs.finish()`; `Disconnected` and a closed command
  channel end it with a message (`end_running_tab`).
- `add_rows`: a chunk whose set no longer fits the arena fails the query in that tab and in the
  session with `result too large`, and stops routing that query's events.
- `Rows` is handed to the session as a clone of the chunk so it keeps counting rows; the chunk is
  bounded by the worker's `Batcher` (commented at the call site).
- `show_editor` draws `tabs.show_bar` and the active tab's buffer; the buffer writes in
  `apply_palette_action`/`insert_at_cursor` go to the active tab.
- A `Definition` answer opens a new tab titled after the object (`show_definition`,
  `definition_title` set by `request_definition`).
- Tabs: `open_tabs` restores them from the store on start (`tabs_error` when the store refuses),
  `save_tabs` writes them on exit, `save_tabs_when_due` every `TABS_SAVED_AFTER` (30 s) and only
  when they differ from what the store holds.
- Results-area state (`tab`, `widths`, `cell`, `query_sql`, `plan_error`) belongs to the tab on
  screen; `results_of` (the tab's address — `Tabs` names no tab) retires it when another tab comes
  forward.

### `src/ui/app/view.rs`
- `show_results` draws the active tab's slots: its result sets, its pinned sets as extra result
  tabs labelled `📌 <title>` with a `×` button, and its `Plan` tab; a `📌` button pins the set on
  screen. `show_tab_results` resets the area when the tab changes; `show_slot`/`ensure_widths` work
  per slot instead of per session set.
- `show_status` takes `&mut self` and shows the running tab's status while a query runs
  (`query_status`), the session's afterwards; `tabs_error` and `run_error` join the red lines.

### `src/ui/app/run.rs`
- `run`/`explain` refuse while a query runs with `ANOTHER_RUNNING` ("another query is running") in
  the status line; `send_run`/`send_explain` call `tabs.start(query_id)`; `clear_results` no longer
  touches plans (the tab does that); `send` ends the running tab when the channel is closed.

### `src/ui/app/export.rs`, `src/ui/app/panels.rs`
- Export/copy/cell-viewer take the set the results area draws (`set_of(self.tabs.active(), self.tab)`)
  instead of an index into `session.sets`; `write_export`/`copy_set`/`apply_asks` lost their index
  argument. Panel inserts write to the active tab's editor.

### Tests
- New `src/ui/app/tests/tabs.rs`: tab strip drawn by the editor; rows land in the tab that ran them
  and the status line follows them; closing the running tab drops later rows; a run while another
  tab runs is refused and said; pinning keeps a result tab through the next run; the `×` on a pinned
  tab forgets it; a definition answer opens a new tab titled after the object; the app starts with
  the tabs the store saved; `on_exit` saves them; the interval save writes only changed tabs; the
  ignored 4 GiB `result too large` test.
- `plan.rs`: new `a_plan_of_another_tab_leaves_the_results_on_screen`.
- `catalog.rs`: `a_definition_answer_opens_its_tab_and_a_stale_one_does_not` (was "replaces the
  buffer").
- `export.rs`, `run.rs`, `panels.rs`, `plan.rs`, `catalog.rs`: updated to the new fields/signatures.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings; `568 passed; 0 failed; 4 ignored` (lib), `43 ignored` (live tests),
`2 passed` (integration), examples 0 tests.

## Left open

- The results-area state of a tab (selected result tab, sampled widths, open cell, and the script an
  `INSERT` export names) is keyed to the on-screen tab by its address, because `Tabs` exposes no tab
  identity; switching tabs retires it, so exporting an `INSERT` from a tab you switched back to names
  `[dbo].[export]` until it runs again.
- The egui cursor id of the editor is shared by the tabs, so a quick-search insert into a tab that was
  just switched to uses the cursor of the tab it replaced (clamped to the new buffer).
- The 4 GiB `result too large` test is `#[ignore]`d, as it was in `session.rs`.

KANBAN-DONE P-24
