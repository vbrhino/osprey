# F-14 implement r1

## Changed
- `src/model/filter.rs` (new): `filter_rows(rs, base, needle)`, case-insensitive any-cell match, keeps base (sort) order, parallel above 32 768 rows; 5 tests.
- `src/model/mod.rs`: `pub mod filter`.
- `src/ui/app/filter.rs` (new): Ctrl+F box, count `N of M` (space-grouped), filter thread, `order_in`/`serial_of`; Esc / × closes and restores.
- `src/ui/app.rs`: filter fields, drain in `ui()`, `mod filter`.
- `src/ui/app/sort.rs`: `order_of` takes the filter answer (filtered order wins, built on the sort order).
- `src/ui/app/{export,aggregate,view}.rs`: pass the filter to `order_of`; aggregate asking carries the filter serial; header sort arrow no longer depends on `order` being Some.
- `src/ui/app/tests/{filter,sort,mod}.rs`: 4 tests (Ctrl+F + case + count; Esc restores order and sort; sort on filtered set; copy and export follow filter).
- `examples/perf_core.rs`: scenario `filter_text_1m` (budget 1000 ms); measured 26 ms median release; scenario indices in its tests shifted.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1143 lib tests pass).

## Open
- Filter box is app-wide, not per tab: it follows the user to the next result set.
- Selection is by display row and is not reset when the filter changes (same as sort).
- Not filtered while a query still streams.

KANBAN-DONE F-14
