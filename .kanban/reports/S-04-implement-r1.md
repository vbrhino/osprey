# S-04 implement r1

## Changed
- `src/ui/app/search.rs` (new): `IndexFields`, the app's own per-link mapping cache. Its request ids start at `1 << 63` so they never collide with the tree's. `App` methods:
  - `ask_index_fields`: sends `ListFields` only when neither the tree nor the cache has the index or has it pending.
  - `index_types`: tree first, then cache.
  - `run_index_query`: editor gets `console(types)`, then it runs; an Err goes to the status line and nothing is sent.
  - `run_tab_query`
  - `sort_index_tab`: `cycle_order` on a clone; a refused order says so and is not kept.
  - `add_index_column_filter`: mapping type, op = `operators(es_type)[0]`, focus.
  - `add_index_value_filter`: Equals / NotEquals, then runs.
- `src/ui/app.rs` (+6 lines):
  - adds the `index_fields` field and `mod search`;
  - `EsListed`/`EsListFailed` also go to `index_fields.apply`;
  - `Connected` forgets the link's types.
- `src/ui/app/panels.rs`: `open_index_tab` asks for the mapping, then `run_index_query`.
- `src/ui/app/view.rs`:
  - the filter bar shows on index tabs with the search box (`Some(&mut query.search)`); Apply, Remove and Clear go to `run_tab_query`; Clear also empties the search;
  - the grid is `filterable` on index tabs; header Sort goes to `sort_index_tab`; the sort arrow comes from `IndexQuery.order`;
  - the filter bar sits in its own horizontal `ScrollArea`. Without it, search box + 2 chips overflowed the row and widened the results `Ui`, so the grid could never scroll to its right-hand columns (found by the UAT).
- Tab detach: `run_index_query` sets `editor_text` to the written request. `Tab::sync_table` (tabs.rs, out of bounds) compares against `console(&{})`, and without this the tab would detach on its first frame.
- Tests:
  - `src/ui/app/tests/index_tabs.rs` (new, 7 tests against a fake ES handle): mapping asked once, search box Enter runs typed request and keeps the bar, translator error says so and sends nothing, header click server-orders asc→desc, full-text header refused and not kept, header chip takes the mapping's default op plus focus, Exclude goes to `must_not`. Mutation-checked: removing the `editor_text` sync, or the refused-sort guard, each fails one test.
  - `src/ui/app/tests/es.rs`: removed `the_hits_of_an_index_tab_sort_on_a_header_click` (local sort; the AC now wants server sort).
  - `src/ui/app/tests/es.rs` and `table_tabs.rs`: a few helpers made `pub(super)` for reuse.
- `tests/uat/es.rs`: scenario `finding_paid_orders_of_one_customer_without_a_query`.
- `tests/uat/support.rs` (**outside the brief's boundaries**): two helpers the scenario cannot do without.
  - `scroll_until(wanted, anchor, right)` sends a mouse wheel. `status` sits right of the wide `lines` column, off-screen in the 1400 px window.
  - `click_hint(hint)` clicks a text box by its placeholder. The search box has no accesskit label.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1004 passed, 5 ignored).
- UAT command from the brief → 9/9 passed, including the new scenario:
  - orders: request has `term customer_id: 42` + status chip, status line `2 rows in`, no open/shipped/cancelled cell visible with the status column scrolled into view;
  - customers: `Gent` → `285 rows in`, no other city visible.

## Open
- The UAT `status` chip uses the keyword default `contains paid` (wildcard), not `=`. The operator combo has no accesskit label, so kittest cannot switch it. Same result set: only `paid` contains "paid".
- The status line shows rows received (≤ 1000), not `hits.total`. Showing the total needs the ES worker (out of bounds).
- `Tab::sync_table` still compares against `console(&BTreeMap::new())`. A hand edit that reproduces exactly the untyped text keeps the tab bound. Harmless; the real fix belongs in tabs.rs.
- The filter bar's chip `Frame` does not wrap inside `horizontal_wrapped` (filter_bar.rs, S-02). The overflowing chip now scrolls instead of widening the results area.

KANBAN-DONE S-04
