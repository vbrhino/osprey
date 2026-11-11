# Q-25 review — architecture (r1)

Checked: `git diff build...HEAD`; fmt, clippy -D warnings and tests pass (743 passed). Files touched stay inside `src/ui/app/*`; no new traits/generics; `std::sync::mpsc` and a short-lived thread like export; UI never blocks.

## Findings

- src/ui/app/view.rs:~468 (`order: order_of(tab)`), src/ui/app/export.rs (`copy_set`, `write_export`, `show_cell_viewer`) — the permutation is per tab (`Tab.order`) but is applied to every result slot (`Set(n)`, `Pinned(n)`), while `Asking.slot` is only used to drop stale answers. Sort `Set(0)`, then switch to `Set(1)` or a pinned set: the grid, cell viewer, copy and export of that other set are drawn through set 0's permutation (wrong rows; indices beyond a shorter set's row count; the header arrow is shown on a set that was never sorted). Violates "display order is what the user sees and gets". Fix: store which slot the order belongs to (e.g. in the order tuple or a sibling field on Tab/App) and have `order_of` return it only for that slot, or clear/ignore it when `self.tab` differs from the sorted slot. Add a test: sorted set 0, view set 1, assert natural order in grid, viewer and export.
- src/ui/app/sort.rs:70 (`sort_request`) — click on a slot whose column is not the sorted one, or on another slot than the sorted one, cycles from the other slot's order (`tab.order` consulted regardless of slot): clicking `qty` in set 1 after sorting `qty` in set 0 turns it descending / off instead of starting ascending. Same root cause as above.

## Not findings
- Single `Option<Asking>` (one pending sort at a time, newer click replaces older) is fine and matches the stale-drop criterion.

VERDICT: rework
KANBAN-DONE Q-25
