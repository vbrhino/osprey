# Q-24 review: code-guidelines, round 1

fmt, clippy `-D warnings` and tests green. No `#[allow]`, no `unwrap`/`expect` outside tests, no new public items beyond the card, no Cargo.toml change.

Findings (all minor, none a defect):

- src/ui/app/view.rs:~397-415 (`show_table_filter_bar`) — `Remove` and `Clear` re-fetch `self.tabs.active().table.as_mut()` and bounds-check `index` although `table` from the first borrow is still usable (NLL: its last use is before `run_table_query`). Use `table.filters.remove(index)` / `table.filters.clear()` directly; drops two `if let` layers and a dead `Option` branch.
- src/ui/app/run.rs `run_table_query` — `table.clone()` (whole `TableQuery` with filters) per run only to call `sql()`. `let result = self.tabs.active().table.as_ref().map(TableQuery::sql)` then `match` avoids the clone.
- src/ui/app/run.rs `sort_table_tab` — clone + write-back; `as_mut()` then `cycle_order` mutates in place (borrow ends before `run_table_query`).
- src/ui/app/view.rs `column_of` — `.cloned()` clones the whole column, then moves two fields; `.map(|c| (c.name.clone(), c.type_name.clone()))` clones only what is used. `cell_of` then calls `column_of` again, doing the lookup twice.
- src/ui/app/view.rs:85 and `sync_table_tab` — `editor_text.clone_from` copies the whole buffer twice per frame (once in `show_tab_results`, once in `sync_table_tab`). The first is redundant after `sync_table_tab` runs; keep one.
- src/ui/app/view.rs `show_slot` — `let tab: &Tab = ...` annotation and the added `Tab` import only exist to downcast `&mut`; `let tab = &*self.tabs.active();` states it without the import.

VERDICT: accept
KANBAN-DONE Q-24
