# F-13 implement r1

## Changed
- `src/model/aggregate.rs` (new): `aggregate(rs, order, rows, cols)`, `describe`, `Aggregate`, `Numbers`. NULLs excluded; sum/avg/min/max only when every value is a number (NaN/inf = text); mixed gives count + distinct only. Tests in-file.
- `src/model/mod.rs`: `pub mod aggregate`.
- `src/ui/grid.rs`: block selection. `GridView.extent`, `GridAction::Extend(Option<Selection>)`; Shift-click and Shift+arrow grow the block, plain click/arrow end it; block highlighted. 3 tests.
- `src/ui/app/aggregate.rs` (new): aggregate computed on a thread over a clone of the set (like local sort), stale answers dropped by `Asking` key; status text.
- `src/ui/app.rs`, `src/ui/app/view.rs`: fields (`extent`, `aggregate`, channel), drain per frame, status line shows it, extent cleared with `cell`.
- `src/ui/app/tests/aggregate.rs` (new), `tests/sort.rs` (`free_query_tab` pub(super)), `tests/mod.rs`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1122 passed).

## Open
- architecture.md has no F-13 signatures; the new public items (`GridView.extent`, `GridAction::Extend`, model::aggregate) are my design.
- Sum/avg via f64 (decimal precision beyond ~15 digits is lost).
- Clone of the set happens on the UI thread (same as sort); the 1M-cell scan is off-thread. No timing test for 1M cells.

KANBAN-DONE F-13
