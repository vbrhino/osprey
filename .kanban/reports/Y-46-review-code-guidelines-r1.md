# Y-46 review — code-guidelines, round 1

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean.
No `unwrap()` outside tests, no `#[allow]`.

## Findings

- src/ui/app/views.rs:424-456 vs src/ui/app/search.rs:107-141 — "field → type" lookup written twice (tree listing mapped to `(name, detail)` pairs, then the app's own `learnt`), and the two disagree: `index_types` merges tree and own, `active_types` takes own only when the tree has none. Duplicated closure plus a silent divergence; one helper on `App` should serve both.
- src/ui/app/views.rs:167-173, 360-366, 401-407 — the `link(profile_id) → session.context → server_name.clone()` chain is copied three times. Extract one `server_name_of(profile_id) -> Option<String>`.
- src/ui/app/views.rs:261-325 — `show_index_view_menu` runs every frame, even with the menu closed. It clones the `Layout` and builds `fields`, `drawn` and `hidden` (`Vec<String>`s) each time. Same per-frame cost in `drawn_columns` (views.rs:104) and the new `layout: Vec<usize>` in `show_grid` (grid.rs:~624). Borrow the layout (`get(&tab_id)`) and build the lists inside the `menu_button` closure, which only runs while open.
- src/ui/app/views.rs:395-420 — `view_of_active_tab` clones the whole `IndexQuery` (`tab.index()?.clone()`) just to read `index`, `filters` and `order`. `IndexView::of` already copies what it keeps, so the clone is a second copy. It also clones the layout. Borrow instead.
- src/ui/app/views.rs:218-232 — runs every frame. After the debounce it resets `written = Instant::now()` and collects `owed` into a fresh `Vec` (cloning every key and view) even when `pending` is empty. Return early on `pending.is_empty()` before touching `written`.
- src/es/index_query.rs (`IndexView::of`, ~l.139-150) — `types.get(field).is_some()` should be `contains_key`, and `types[&chip.column]` looks the key up a second time. Use `if let Some(es_type) = types.get(&chip.column)` and insert it.
- src/ui/app/views.rs:329-334 — `hide_index_column` binds `index_tab` then early-returns; `let Some(..)`/direct `if self.tabs.active().index().is_none() { return; }` is the shorter form. Taste only.
- src/ui/app/views.rs:74-86 — `at as isize` / `to as usize` casts; `checked_add_signed` on `at` removes the manual bounds check. Taste only.

## Standards checks

- One-line `///` doc on every new item: present. Many are multi-line; matches the surrounding repo style, not flagged.
- Tests carry a one-line bug comment: yes. No private helper tested directly (grid tests go through `show_grid`/`frame_of`, store tests through `Store`).
- Row heights untouched.

VERDICT: accept

KANBAN-DONE Y-46
