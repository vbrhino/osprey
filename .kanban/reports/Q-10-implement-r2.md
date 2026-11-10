# Q-10 — implement report (r2, rework of the test-coverage findings)

Branch `kanban/Q-10`, commit `bf7a754 Q-10: tabs: table identity per database and schema, sharper tab tests`
(on top of `2f42a28` from round 1). Only `src/ui/tabs.rs` touched (+56 / −3).

## Findings fixed

| Finding | What changed |
| --- | --- |
| `same_table` could drop the database/schema comparison and every test still passed | new test `a_table_of_another_schema_or_database_opens_its_own_tab`: `shop.sales.orders`, then `shop.hr.orders`, then `other.sales.orders` — each opens its own tab (indices 1/2/3, titles `sales.orders`, `hr.orders`, `sales.orders`), and re-opening `shop.sales.orders` returns its own index again |
| free-tab reuse only covered by a tab whose SQL differs | new test `a_free_tab_titled_and_filled_like_a_table_is_not_reused_for_it`: a restored tab titled `sales.orders` holding exactly `query.sql()` with `table: None` is left alone; `open_table` adds a second tab |
| `editing_the_sql_of_a_table_tab_…` only an unrelated edit | same test now also asserts: typed something and put the generated SQL back → still a table tab; a one-character edit (`sql + " "`) → `table` becomes None (kills a trimmed/prefix comparison) |
| `start` clearing `order` not proven to be the running tab only | `start_clears_the_local_sort_of_the_tab_it_runs` now gives both tabs an order, runs the first, asserts the first is cleared and the second keeps `Some((2, true, [9]))` |
| code-guidelines note: `query.sql().unwrap_or_default()` silently swallows `Err` | comment above the call: the query reaching here comes from the tree, unfiltered, so its SQL builds; an unfinished filter opens an empty editor and keeps its filters on the tab |

Not acted on (reviewer marked them no-action / out of card scope):
- `sync_table` has no caller yet — app wiring belongs to Q-12/Q-24 (`src/ui/app/**`).
- `architecture.md` still lists the old `Tab` fields — overseer doc pass.
- `sync_table` builds a `String` per call, `order` as an anonymous 3-tuple — taste notes, shape dictated by the card.

## Mutation check (proof the new tests bite)

Temporarily broke three things — `same_table` matching on table name only, `sync_table` comparing
`trim()`ed text, `start` not clearing `order` — `cargo test -q tabs::` failed 3 tests
(`a_table_of_another_schema_or_database_opens_its_own_tab`,
`editing_the_sql_of_a_table_tab_makes_it_a_free_query_tab`,
`start_clears_the_local_sort_of_the_tab_it_runs`). File restored, suite green again.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green: clippy `Finished dev profile …` (no warnings), unit suite `664 passed; 0 failed;
5 ignored` (was 662), integration suites ok (43 ignored live-target tests, 2 passed).
`tabs::` alone: 65 passed, 1 ignored.

## Left open

- `sync_table` still has no caller; the card that wires table tabs (Q-12/Q-24) must call it once per
  frame, otherwise AC4's "after a frame" never happens.
- `open_table` on a query whose `sql()` fails opens a tab with an empty editor and keeps
  `table: Some(query)`; unreachable from Q-24's `TableQuery::new(..)`.
- Table identity is an exact (case-sensitive) match on database/schema/name; Q-14 adds the profile id
  to that identity, Q-25 fills the `order` permutation.

KANBAN-DONE Q-10
