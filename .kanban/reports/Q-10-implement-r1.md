# Q-10 — implement report (r1)

Branch `kanban/Q-10`, commit `2f42a28 Q-10: tabs: table tabs and local sort state`.

## Changed files

- `src/ui/tabs.rs` (only file touched; +179 / -2)
  - `Tab` gains `pub table: Option<TableQuery>` and `pub order: Option<(usize, bool, Vec<u32>)>`
    (column, descending, permutation); `fresh_tab` starts both at `None`.
  - `impl Tab`: `pub fn sync_table(&mut self)` — drops `table` when the editor text no longer
    equals `TableQuery::sql()`. A query whose SQL cannot be built (a half-typed filter chip) leaves
    the tab as it is, so an unfinished chip does not throw the table away.
  - `Tabs::open_table(&mut self, query: TableQuery) -> usize` — reuses the tab already browsing
    that database/schema/table (touching nothing on it: filters, order, results, editor all stay),
    else appends a tab titled `schema.table` with `query.sql()` in its editor and
    `table: Some(query)`, makes it active, returns its index.
  - `Tabs::start` also clears `tab.order` (doc updated).
  - private `fn same_table(Option<&TableQuery>, &TableQuery) -> bool` for the identity of a table.
  - 7 tests added at the bottom of `mod tests`, each named for the bug it catches.

No other file needed a compile fix: `Tab` is only constructed in `fresh_tab`, and `open_table` has
no caller yet (Q-24 wires it).

## Acceptance criteria

- [x] `open_table` adds a tab titled `schema.table`, editor text `query.sql()`, `table: Some(query)`, active, returns index — `open_table_adds_a_tab_titled_schema_table_holding_its_sql`
- [x] same database/schema/table again focuses that tab, keeps filters and order — `opening_a_browsed_table_again_focuses_its_tab_and_keeps_its_state`
- [x] a different table opens a second tab; a free query tab is never reused — `a_table_opens_a_tab_of_its_own_and_never_takes_a_free_query_tab`
- [x] edited editor text drops `table` (pure `Tab::sync_table`) — `editing_the_sql_of_a_table_tab_makes_it_a_free_query_tab`, plus `a_table_whose_sql_cannot_be_built_keeps_its_tab`
- [x] `start` clears `order`; the sort survives switching tabs — `start_clears_the_local_sort_of_the_tab_it_runs`, `switching_tabs_keeps_every_tabs_local_sort`

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green: clippy `Finished dev profile …` (no warnings), `test result: ok. 662 passed; 0 failed;
5 ignored` (unit), plus the integration suites ok (43 ignored live-target tests, 2 passed).

## Left open / notes for review

- `open_table` is total: when `query.sql()` returns `Err` (filters that `predicate()` refuses), the
  new tab gets an empty editor and still keeps `table: Some(query)`. Q-24 only ever calls it with
  `TableQuery::new(..)`, which always builds, so this branch is unreachable in the app; if the
  overseer prefers a different fallback (e.g. `open_table` returning the tab as a free query tab),
  that is a one-line change.
- `sync_table` is not called from the app yet — calling it once per frame belongs to Q-24
  (`src/ui/app/**`), outside this card's boundary.
- Table identity is an exact match on database/schema/name (SQL Server identifiers come from the
  same tree, so no case folding); Q-14 adds the profile id to that identity.
- `Tab.order` is only stored here; nothing computes the permutation yet (Q-25).

KANBAN-DONE Q-10
