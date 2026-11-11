# Q-12 review — test-coverage (r1)

fmt, clippy -D warnings, cargo test: all green (685 passed).

Findings:

- src/ui/explorer.rs:~1060 — `a_click_on_a_table_name_asks_to_open_it` covers only the tree row. The `show_row` path (favorites branch, explorer.rs:336) also returns `OpenTable` and has no test. If its `response.clicked()` push is dropped or its sense changed, nothing fails. Criterion 1 says "a table or view row"; favorites rows are rows. Why it matters: second, separate click site with its own code.
- src/ui/explorer.rs:~1060 — no test with a view. The match arm is shared (`Table | View`), but the test fixture answers `Objects` with items for `ObjectKind::Table` only. A split of the arm would go unnoticed. Low risk; cheap to extend (answer a `Views` item, click it).
- src/ui/explorer.rs:~1060 — criterion 2 (context menu keeps Select top 1000, Copy name, Favorite, Script definition) has no test. The menu was moved from `response.context_menu` to `header.response.container_context_menu` on the new header; a secondary click on the name or row could silently stop opening the menu. `object_menu` is drawing code (exempt), but the attachment point is the behaviour that changed. A secondary-click frame asserting the four labels are painted would catch it.
- src/ui/explorer.rs:~1060 — name click "does not toggle" is asserted only indirectly (no `Send` action). It would not catch a toggle when the columns are already loaded (cached; no `Send` is emitted then). Assert the body is not drawn after the click (e.g. `OrderId` not in `drawn.texts()`).
- src/ui/app/panels.rs:70 — new `ExplorerAction::OpenTable` handler (puts `select_top_sql` in the editor) has no test. It is new app behavior, not only a compile fix. Check whether panels.rs has a test harness for explorer actions; if so, one test: `OpenTable` sets the active editor text to the SELECT.
- Removed behaviour: double click on a table name used to push `InsertSql`; now gone. No test pins its removal (a leftover double-click handler would double-fire with the click). Minor.

Not findings: `a_click_on_the_arrow_asks_for_the_columns` is a useful counterpart (catches name swallowing the arrow). Helpers (`frame`, `answer`, `click_at`, `ctx_without_animation`) are test scaffolding, fine.

VERDICT: rework

KANBAN-DONE Q-12
