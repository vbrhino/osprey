# F-22 implement r1

## Changed
- `src/ui/grid.rs`: `GridLink`, `GridView.links`, `GridAction::Follow`; the cell menu lists a link only on a row where none of its cells is NULL. Test added. (outside the listed boundaries; the cell menu lives here)
- `src/ui/app/follow.rs` (new, `mod follow` in `src/ui/app.rs`): builds the entries from the tab's cached `TableDetails` (`references` -> `Go to referenced row: <table>`, `referenced_by` -> `Referencing rows: <table>`, constraint name appended on a label clash); `follow_link` opens/reuses the target table tab, sets one `=` chip per key column, runs it.
- `src/ui/app/view.rs`: table tabs load their details on first draw (cached in the tab, no new catalog query), pass links to the grid, handle `Follow`.
- `src/ui/app/tests/follow.rs`: composite key filters all columns across schemas; NULL key shows no entry; following again replaces chips.
- `tests/live.rs`: composite key across schemas `fk_a`/`fk_b` leads to the one row.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1258 passed). Live test passes on 127.0.0.1:14330.

## Left open
- Target `schema.table` is split at the first `.` of `ForeignKey.table`; a schema name containing a dot would be misread.
- Chip value types use the source column's type (FK columns match their target's type).
- `sys.foreign_keys` queries unchanged: reused `table_details`.

KANBAN-DONE F-22
