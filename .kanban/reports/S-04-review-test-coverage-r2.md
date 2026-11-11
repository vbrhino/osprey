# S-04 review — test-coverage, round 2

Checked: `git diff c14eb7c..HEAD` (24e965d, 32de4aa). `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` pass (1010 unit tests; the UAT is `#[ignore]`).

## Round 1 findings

| # | Finding | Status |
|---|---|---|
| 1 | `Filter on this value` (Equals) untested | Fixed: `filter_on_this_value_runs_the_cell_typed_by_the_mapping` asserts an Equals chip, one Execute and no `must_not`. |
| 2 | Value-filter test blind to mapping vs grid type | Fixed: the same test clicks `customer_id` (grid `double`, mapping `integer`) and asserts `"customer_id": 42\n`. |
| 3 | Tree-already-has-fields branch untested | Fixed: `an_index_the_tree_listed_is_typed_by_the_trees_mapping` expands the index in the tree first. It asserts that no ListFields is sent and that a chip goes out as a number, so a tab that ignored the tree's mapping would fail. |
| 4 | `IndexFields::apply` failure and `forget` untested | Fixed: `a_failed_mapping_is_asked_again_on_the_next_open` and `a_reconnect_forgets_the_mapping`. Each fails if its branch is removed. |
| 5 | Third header click (order off) untested | Fixed: `a_header_click_orders_the_search_on_the_server` now asserts the bare request and no `"sort"`. |
| 6 | Clear/Remove on an index tab untested | Fixed for Clear: `clear_drops_the_chips_and_the_search_and_runs_the_bare_request`. Remove was not required by the finding. |
| 7 | UAT hard-codes 285 rows | Fixed: it now asserts the rows are narrowed (not 1000) and not empty. No race: Enter puts the status on Running inside `key()`'s steps, the same as the orders half. |

## New code in this round

The changed code is covered:
- **Fields with no mapping:** chips on fields the mapping lacks now take type `""` instead of the grid's guess. `a_chip_on_a_field_the_mapping_lacks_runs` covers this.
- **Sort roll-back:** `sort_index_tab` now restores the previous order when the translator refuses. `a_full_text_header_says_it_cannot_sort_and_keeps_no_order` covers this.

No new defects found in this facet.

VERDICT: accept
KANBAN-DONE S-04
