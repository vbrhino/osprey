# Q-12 — Explorer: click a table name to open it

You implement card Q-12 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-12-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Rework `show_object` for tables and views in `src/ui/explorer.rs` with
`egui::collapsing_header::CollapsingState::load_with_default_open(..).show_header(ui, |ui| ..).body(..)`.

## Constraints
- The app (`src/ui/app/panels.rs`) handles `OpenTable` like `InsertSql(select_top_sql(..))` for now
  (elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)); Q-24 replaces that.
- Keep the retry-on-toggle behaviour of `retry_toggled` for the new header.

## Boundaries
`src/ui/explorer.rs`, the one match arm in `src/ui/app/panels.rs`.

## Acceptance criteria
- [ ] a table or view row is an arrow (toggles the columns, lazy-loaded as now) plus a clickable name; a click on the name returns `OpenTable { database, schema, name }` and does not toggle
- [ ] the context menu keeps Select top 1000, Copy name, Favorite, Script definition
- [ ] an explorer test drives a click on a table name and finds exactly one `OpenTable` with the right parts

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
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




