# Q-24 review — architecture, round 1

Scope checked: `git diff build...HEAD` touches only `src/ui/app.rs` (two private fields) and `src/ui/app/*.rs` (+ tests), as `architecture.md` assigns to Q-24. No `Cargo.toml`, `lib.rs`/`mod.rs`, `tabs.rs`, `grid.rs`, `filter_bar.rs` or `table_query.rs` changes. Calls match the fixed signatures: `Tabs::open_table(i64, TableQuery)`, `TableQuery::{new, sql, cycle_order}`, `Filter::{new, on_value}`, `show_filter_bar(ui, &mut [Filter], Option<usize>)`, `GridView { order, sorted, filterable }`, `GridAction::{Sort, FilterColumn, FilterValue}`. Generated SQL goes through `self.run(sql)` → run gate → `Command::Execute` over the existing mpsc channel; nothing blocks the UI, no new shared state. No new traits/generics. `cargo fmt --check`, `clippy -D warnings`, `cargo test` (716 passed) green.

## Findings

- `src/ui/app/view.rs:444-466` — `sorted` and `filterable: tab.table.is_some()` apply to every slot drawn by `show_slot`, including `ResultsTab::Pinned(_)`. A pinned snapshot on a table tab gets the live query's sort arrow (its rows are not in that order) and its header/cell menus drive the live table query (`apply_grid_action` → `column_of(slot, ..)` reads the pinned set's columns). Why: the comment "the server sorted these rows" is false for a pinned copy; the arrow lies. Fix: only `ResultsTab::Set(_)` gets `sorted`/`filterable`; pinned slots draw with `None`/`false`.
- `src/ui/app/view.rs:87-96` + `run.rs:242-252` — two rules decide "hand edit": the app's `editor_text` snapshot and `Tab::sync_table`'s compare against `table.sql()`. The second exists only because `run_table_query` writes the editor without updating `editor_text`. Gap: with a chip holding a refused value (`qty = abc`), `sql()` is `Err`, so a real hand edit keeps the table; the bar stays and the next Apply overwrites the typed SQL. Fix (in scope): `run_table_query` sets `self.editor_text` to the SQL it writes, and `sync_table_tab` drops `table` on any change instead of delegating to `sync_table`.

VERDICT: accept
KANBAN-DONE Q-24
