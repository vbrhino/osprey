# F-22 implement r2 (review rework)

## Changed
- `src/ui/app/tests/follow.rs`: chips asserted by column/value; `Referencing rows` test (child tab, chip on the child column, SQL); `follows_of` test (partial key gives no entry, case-insensitive match, label clash gets the key name, no entries for non-`Set` slot / non-table tab / details not ready).
- `src/ui/grid.rs`: test that a link stays out of the menu of a column outside its key.
- `tests/live.rs`: asserts `pairs` in both directions and runs the reverse query (2 child rows for parent (1, 2)).
- `src/ui/app/follow.rs`: comment on why chips are re-assigned after `open_table`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green. Live test passes on 127.0.0.1:14330.

## Left open
- Live test builds the query from live details by hand: `follows_of` is crate-private and not reachable from `tests/`. Chip/type logic is covered by the app tests.
- `follows_of` still rebuilds per frame (informational, left).

KANBAN-DONE F-22
