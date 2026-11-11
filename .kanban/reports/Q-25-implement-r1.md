# Q-25 — implement report (r1)

Branch `kanban/Q-25`, commits `f80a3e6` (implementation) and `38d6ad0` (tests + cycle fix).

## What changed

| File | Change |
|---|---|
| `src/ui/app/sort.rs` (new) | The sort job, mirroring `export.rs`: `Asking` (tab id, query id, result tab, column, direction), `Answer` (ask + `Vec<u32>`), `App::drain_sorts`, `App::sort_local` (cycle + short-lived thread with a clone of the set, `model::sort::sort_order`, answer over a channel, repaint), `App::sort_request` (cycle asc → desc → off, refuses a tab that streams its rows), `App::apply_sort` (stale check), helpers `order_of`, `source_row`, `display_rows` |
| `src/ui/app.rs` | Fields `sort: Option<sort::Asking>`, `sort_tx`, `sort_rx` + their channel in `with_worker`; `drain_sorts()` in `eframe::App::ui`; `mod sort;`. No method added to `app.rs` |
| `src/ui/app/view.rs` | `show_slot` hands the grid `GridView::order` from the tab's permutation and marks the header from the tab's own order (table tabs keep the query's `ORDER BY` arrow); `apply_grid_action` takes `ctx` and routes `Sort(col)`: table tab → `sort_table_tab` (re-run), free query tab → `sort_local` |
| `src/ui/app/export.rs` | Cell viewer maps the display row through the permutation (`source_row`) before reading the cell; `copy_set` and `write_export` pass the order to `model::export::export`; `export_outcome` counts display rows |
| `src/ui/app/tests/sort.rs` (new), `tests/mod.rs` | 8 tests (below) |

Row copy needed no change: `ui/grid.rs` already maps the display row through `GridView::order`, which the app now passes.

## Acceptance criteria

- `Sort(col)` cycles asc → desc → off on that tab's `order`; permutation from `model::sort::sort_order` on a thread with a clone of the set, delivered over a channel — `a_header_click_orders_the_rows_of_the_tab_that_asked`, `the_same_header_turns_the_order_around_and_then_turns_it_off`, `an_order_answer_for_another_tab_or_another_set_is_dropped`, `an_order_answer_of_a_query_the_tab_ran_again_is_dropped`
- `Sort` ignored while the tab's query runs — `a_header_click_while_the_tab_streams_its_rows_orders_nothing`
- grid / cell viewer / row copy / export follow the permutation — grid and header arrow asserted in the first test, `the_cell_viewer_shows_the_cell_under_the_sorted_row`, `an_export_writes_the_rows_in_the_order_the_tab_shows_them`; row copy is covered by the existing `ui/grid.rs` order tests
- running the tab again clears its order — `Tabs::start` already cleared it (Q-24); `running_the_tab_again_clears_its_order_and_its_arrow` covers the app side (order gone, header drawn without an arrow)

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `743 passed; 0 failed; 5 ignored` (lib), plus the integration suites (43 ignored live tests, 2 passed). Sort tests run three times in a row without flaking.

## Open points

- Staleness is judged against the tab on screen: `Tabs` exposes no way to reach a non-active tab from `src/ui/app/**` (its `tabs` vec is private and the boundary forbids touching `ui/tabs.rs`), so a sort whose answer arrives after the user switched tabs is dropped rather than filed in the tab that asked. A `Tabs::find_mut(id)` would let it land there; not added because it is outside this card's boundary.
- A tab keeps one permutation for all its result sets (the architecture's `Tab.order` is per tab): sorting set 1 of a multi-set tab replaces the order set 0 was drawn in.
- No new public items beyond the fixed signatures; `sort.rs` items are `pub(super)`.

KANBAN-DONE Q-25
