# Q-25 review — architecture (r2)

fmt, clippy -D warnings, tests pass (751 passed).

## r1 findings
- Per-tab order applied to every slot — fixed: `App.sorted_slot` records (tab, slot); `order_of(tab, sorted_slot, slot)` gates grid, copy, export, cell viewer and header arrow. Tests: `a_set_shows_the_order_it_was_sorted_in`, `sorting_a_pinned_set_orders_that_pinned_set`, `an_order_answer_for_another_set_is_dropped`.
- Click in another slot cycles from the wrong order — fixed: `sorted_of(slot)` returns the order only for the sorted slot; test `a_header_click_in_another_set_starts_ascending`.

## New defects from the fix
None found. A stale `sorted_slot` after a re-run is harmless (`tab.order` is None, both gates return None); `Next` enum is small and not over-engineered.

VERDICT: accept
KANBAN-DONE Q-25
