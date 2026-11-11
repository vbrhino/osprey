# R-22 review — code-guidelines, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]`, no dead code in the diff.

Findings (taste-level, none blocking):

- src/ui/explorer.rs `show_children` — `let mut ready = None; match … { Some(Ready(items)) => ready = Some(mem::take(items)) … }` assigns out of a match arm. A match that returns the value (`let ready = match … { … => Some(take(items)), … => { …; None } }`) reads more idiomatically. Minor.
- src/ui/explorer.rs `show_children_rows` (Objects, `show_starred`) — `Vec<&Item>` / `Vec<&TableRef>` is collected per frame only to index by row. Allocates a pointer vec every frame, O(n) filter pass per frame on a 10k list. Cheap compared to the old clone, and skipped when the filter is empty only in cost, not in work. Acceptable; a filter-empty fast path would index `items` directly. Minor.
- src/ui/explorer.rs `show_children_rows` — `tree_row_height(ui)` is computed for `Node::Databases`/`Schemas` arms that do not use it. Trivial cost; could move into the arms that call `show_rows`. Minor.

No clones left on the per-frame path, map entry is kept (no remove/insert), the `Node` is built once and borrowed. Test added for the scroll-to-last-row behaviour.

VERDICT: accept

KANBAN-DONE R-22
