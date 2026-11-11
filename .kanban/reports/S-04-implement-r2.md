# S-04 implement r2

Round 2 works through the test-coverage findings and the code-guidelines nits. It also fixes one defect found after r1.

## Changed
- `src/ui/app/search.rs`
  - **Fix:** a chip on a field the mapping lacks (`_id`, `_index`) used the grid's type. That type is `keyword`, so the chip defaulted to `contains`, and the translator refused it on Apply (`Like is not available for type `). The chip now takes the type the translator sees, which is none, so it defaults to `=` and runs. `add_index_column_filter` and `add_index_value_filter` lose their `type_name` parameter.
  - `active_search` is replaced by `active_types`, which no longer clones the query.
  - Column and value filters share one helper, `add_index_chip`.
  - `sort_index_tab` cycles the order in place and translates once (`try_run_index_query`). A refused order goes back to the previous one.
  - The request is cloned once fewer.
- `src/ui/app/view.rs`: call sites follow the new signatures.
- `src/ui/app/tests/index_tabs.rs`: 6 new tests and 1 extended.
  - `filter_on_this_value_runs_the_cell_typed_by_the_mapping`: the `customer_id` cell (grid `double`, mapping `integer`) gives an Equals chip and runs with `42` in `filter`, not in `must_not`.
  - `a_chip_on_a_field_the_mapping_lacks_runs`: an `_id` chip runs with a `term`.
  - `an_index_the_tree_listed_is_typed_by_the_trees_mapping`: the user expands the index in the tree and the tree's listing is answered. Opening the index then sends no `ListFields`, and the chip request carries `42`.
  - `a_failed_mapping_is_asked_again_on_the_next_open`
  - `a_reconnect_forgets_the_mapping`
  - `clear_drops_the_chips_and_the_search_and_runs_the_bare_request`
  - `a_header_click_orders_the_search_on_the_server`: extended with a third click. The order goes off and the request has no `sort`.
  - Mutation-checked:
    - Dropping the `in_tree` check, ignoring the tree's types, dropping `forget`, keeping a failed listing pending, and a Clear that keeps the search each fail one test.
    - Swapping the value filter's type for the grid's guess fails only the Exclude test. On the number cell the clause is typed from the mapping anyway, so that mutation changes no behaviour.
- `src/ui/app/tests/es.rs`: `answer_listing` is now `pub(super)`.
- `tests/uat/es.rs`: no fixed counts. `Gent` waits for a finished run, then asserts neither `1000 rows in` nor `(0 rows)`; the other-city checks stay. Dropped `sees_exactly("Gent")`, which could not fail because the search box's own value matches it.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1010 passed, 5 ignored).
- UAT command from the brief → 9/9 passed.

## Open
- `tests/uat/support.rs` (`scroll_until`, `click_hint`, from r1) is outside the card's boundaries. The architecture review accepted it; the overseer should record it on the card.
- `IndexFields` is a second mapping cache, a workaround because `IndexTree` has no public way to ask for an index's fields. Follow-up card: `IndexTree::request_fields(index) -> Option<EsCommand>`. That would remove the cache and its id offset, and the duplicate `ListFields` sent while a tree node is still loading.
- From r1, still true:
  - The UAT's `status` chip uses `contains` (the combo has no accesskit label).
  - The status line shows rows received, not `hits.total` (needs the ES worker).
  - `Tab::sync_table` compares against untyped console text (tabs.rs).
  - The chip `Frame` does not wrap in filter_bar.rs. It now scrolls inside the bar.

KANBAN-DONE S-04
