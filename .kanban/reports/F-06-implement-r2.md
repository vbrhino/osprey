# F-06 implement r2 (rework after architecture + test-coverage reviews)

## Changed
- `src/ui/grid.rs`: `GridView.changed` (source row, column) tints those cells; `src/ui/app/view.rs` passes the
  tab's changed cells for `Set(0)`. (Touches grid.rs, outside the brief's boundaries; needed for the highlight.)
- `src/ui/app/refresh.rs`:
  - script comes from the tab's own editor text, no longer the global `query_sql`
  - a tab that is not on screen loses its refresh (hidden tab stops, as architecture.md says)
  - `delta_key` parsed once at start and kept in `Refresh`; no per-frame parse, `Vec` or `Status` clone; early return when idle
  - `end_refresh()` helper used by the Stop entry; parenthesised condition
- `src/model/delta.rs`: dropped dead `seen` bookkeeping.
- Tests (`src/ui/app/tests/refresh.rs`, `model::delta`): changed cells marked then cleared on next send; read-only SELECT
  is sent; gate question ends the loop; refresh spends no override; closed connection; no second run in flight; stop;
  hidden tab; NULL readings, new keys, fractional and reset values, identical/unlike sets.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1338 lib tests).

## Open
- The tint painting in the grid has no pixel test; the data path (`changed`) is tested.
- Query-log non-recording of refresh runs is not asserted (no cheap history reader in the test harness).
- No live SQL Server check (optional).

KANBAN-DONE F-06
