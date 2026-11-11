# Q-25 — implement report (r2)

Round 2 on the same branch `kanban/Q-25`; commit `b85f2e9` on top of r1 (`f80a3e6`, `38d6ad0`).
Addresses the three r1 reviews: architecture (**rework**), code-guidelines (accept, taste items),
test-coverage (accept, gaps).

## What changed

| File | Change |
|---|---|
| `src/ui/app.rs` | New field `sorted_slot: Option<(u64, ResultsTab)>` — which set a tab's row order belongs to (`Tab.order` is per tab, the fixed signature; the app keeps the set it was computed from) |
| `src/ui/app/sort.rs` | Rework: `order_of(tab, sorted_slot, slot)` hands the permutation out **only for the set it was computed for**; new `sorted_of(slot)` (same rule for the cycle) and a `Next` enum (`Ascending`/`Descending`/`Off`/`Ignored`) so `next_order` only reads state and `sort_local` does the mutation; the set is cloned only when a thread starts (the desc → off click no longer clones the whole set on the UI thread); `drain_sorts` uses `while let Ok(answer) = self.sort_rx.try_recv()` instead of collecting a `Vec` each frame; `apply_sort` records `sorted_slot` with the order |
| `src/ui/app/view.rs` | `show_slot` takes `order` once and draws the header arrow only for the sorted set (a table tab keeps its query's `ORDER BY` arrow) |
| `src/ui/app/export.rs` | Cell viewer, copy and export ask `order_of(tab, self.sorted_slot, self.tab)` |
| `src/ui/app/tests/sort.rs` | 8 → 16 tests (below) |

## Review findings → fix

- **architecture**: sort `Set(0)`, look at `Set(1)` or a pinned set → it was drawn through set 0's permutation, with an arrow on a set that was never sorted; a header click there cycled from set 0's order. Fixed by `sorted_slot`; the permutation is now inert for every other set.
- **code-guidelines**: clone moved after the turn-off branch; the hidden mutation in `sort_request` replaced by `next_order` (pure) + `sort_local` (mutating); per-frame `Vec` in `drain_sorts` gone.
- **test-coverage**: added `a_header_click_on_another_column_starts_ascending`, `an_answer_of_a_replaced_ask_does_not_overwrite_the_new_order`, `turning_the_order_off_discards_a_sort_still_on_its_way`, `a_set_shows_the_order_it_was_sorted_in` (grid + viewer + export of the unsorted set), `a_header_click_in_another_set_starts_ascending`, `a_copy_puts_the_sorted_rows_on_the_clipboard`, `sorting_a_pinned_set_orders_that_pinned_set`, export now asserts the `Export::Done` row count; the combined "another tab or another set" test is split into two, and the other-tab case gives that tab its own rows and the same `query_id` so only the tab-id check can drop it.

Each new test was checked against a mutation of the code it guards: dropping the slot check in
`order_of` fails `a_set_shows_the_order_it_was_sorted_in`; dropping it in `sorted_of` fails
`a_header_click_in_another_set_starts_ascending`; `export(…, None, …)` in `copy_set` fails the copy
test; removing the `*asked == answer.asking` filter fails the replaced-ask test; not clearing
`self.sort` on the turn-off fails the in-flight test.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished`, no warnings; `751 passed; 0 failed; 5 ignored` (lib), integration suites
`0 passed / 43 ignored` (live) and `2 passed`. Nothing pushed.

## Open points

- One `sorted_slot` record for the app: `Tab.order` is per tab (fixed signature) and the record is per
  app, so sorting a set in tab B makes tab A's stored permutation inert — A is drawn in server order
  without an arrow rather than through a permutation the app can no longer attribute to a set. A
  per-tab record (a small map keyed by tab id) would keep both live; not added to avoid unbounded
  state for tabs that were closed.
- Still open from r1: a sort whose answer arrives after the user switched tabs is dropped instead of
  filed in the tab that asked — `Tabs` exposes no way to reach a non-active tab, and `ui/tabs.rs` is
  outside this card's boundary.
- `source_row` (display row past the permutation) and `display_rows` (`min(order.len(), row_count)`)
  keep their out-of-range branches as panic guards; they are not reachable through the app — a
  permutation always covers the set it came from, and a set that changed is a new query whose ask is
  dropped. The coverage review asked for direct unit tests; the brief forbids testing private
  helpers, so they are covered through the app paths (viewer, export) instead.
- Clicks during an in-flight sort cycle from the last **applied** order: the arrow appears when the
  answer lands, so a double click before that re-asks the same direction instead of turning around.

KANBAN-DONE Q-25
