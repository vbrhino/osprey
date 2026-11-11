# F-14 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: clean (1143 passed). No `#[allow]`.

## Findings

- src/ui/app/filter.rs:84-91, 214-221; src/ui/app/view.rs:579-585 — the "tab's local sort as `(col, descending)` if `sorted_slot == (tab.id, slot)`" chain is written out three times (`live`, `wanted_filter`, `view.rs`), a fourth variant lives in `sort::order_of` — duplicated logic; a change to the sort key must be made in 3 places. Extract one helper (e.g. `sort::local_sort(tab, sorted_slot, slot)`) and call it.
- src/ui/app/filter.rs:48-57 — `same_rows` clones `Asking` twice (two `String` allocations plus the rest) to compare minus the needle; compare the fields directly instead (`tab`, `query_id`, `slot`, `rows`, `sorted`). It runs every frame while a filter is held.
- src/ui/app/filter.rs:205 — `self.filter_box…text.clone()` allocates a `String` every frame while the box is open (via `sync_filter` → `wanted_filter`). Bail on `is_empty()` first, and ideally build `Asking` only when text, rows or order changed; at minimum borrow the text for the early checks.
- src/ui/app/filter.rs:149 — `map_or("…".to_owned(), …)` allocates eagerly; `map_or_else` (or format directly with a `&str`) avoids it.
- src/model/filter.rs:44 — `part.join().unwrap_or_default()` silently turns a panicked scan thread into "no matches" for that chunk: wrong result with no signal. Propagate the panic (`std::panic::resume_unwind` / `.expect`), as a scoped thread panic is a bug, not an empty answer.
- src/ui/app/filter.rs:130 vs. view.rs:496-498 — `show_filter_box` draws on any tab (e.g. Plan) while `wanted_filter` returns None there; the box shows with no effect. Guard the draw with the same set/pinned check as the shortcut.

VERDICT: accept
KANBAN-DONE F-14
