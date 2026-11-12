# F-06 implement r1

## Changed
- `src/model/delta.rs` (new, pure): `changed_cells(previous, current, key)`, `compare(previous, current, key, seconds)`.
  Rows matched by key; numeric columns become `<name> delta` + `<name> per s`; a value below the earlier one
  (counter reset) or a new key counts from zero, so deltas are never negative.
- `src/model/mod.rs`: `pub mod delta`.
- `src/ui/app/refresh.rs` (new): per-tab `Refresh`; `refresh_step(now)` (clock passed in, so tests use a fake
  clock), `start_refresh`, `compare_with_previous`, `show_refresh_menu` (Every 10/30/60 s, Stop, Compare with
  previous run, "N changed" label).
  - interval floor 10 s, counted from when the previous run came in
  - only the tab on screen sends; closed tabs lose their refresh
  - failed run: loop removed, tab keeps `Status::Failed(message)`
  - sends only if `Kind::check_read_only(sql)` is Ok and the gate says `Run { allow_write: false }`, else stops
    with a status-line reason; never reconnects; never records history
  - Compare pins the difference as a result tab (`Compare <title>`)
- `src/ui/app/run.rs`: `gate_for` now `pub(super)`; `send_run` delegates to new `start_run(.., refresh)`, which
  for a refresh skips history, `clear_results` and override spending.
- `src/ui/app.rs`: field `refreshes`, `mod refresh`, `tick_refresh` per frame. `src/ui/app/view.rs`: menu call.
- Tests: `src/ui/app/tests/refresh.rs` (5, interval/hidden/failure/read-only/compare-through-the-loop),
  `model::delta` tests (4, incl. two waits snapshots 30 s apart).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1328 lib tests pass).

## Open
- Changed-cell highlighting is not painted: it needs a field on `GridView` in `src/ui/grid.rs`, outside the
  boundaries. The changed cells are computed (`Refresh.changed`) and shown only as a count next to the menu.
- No live check against SQL Server (optional per card).
- Architecture.md gives no signatures for F-06; the public items above are my own.

KANBAN-DONE F-06
