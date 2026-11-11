# F-13 implement r2

## Changed
- `src/model/aggregate.rs`: stops parsing once a cell is non-numeric; `write!` instead of `push_str(&format!)`. Tests added: 2-D block, negatives/padding, text before numbers, exact `describe` text.
- `src/ui/grid.rs`: bug fix found via review item 7 — a plain arrow with a block selected now moves from the selected cell (was the far corner); Shift+arrow grows from the far corner. Test added.
- `src/ui/app/aggregate.rs`: clearer `sorted` key.
- `src/ui/app/tests/aggregate.rs` rewritten: computing state before drain (no inline scan), reversed corners, 2-D, hide on other result tab / ended block, stale answer dropped, sort recomputes.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1127 passed); new app tests rerun 3x, stable.

## Open
- `aggregate_text` stays `&mut self`: `tabs.active()` needs `&mut`.
- Superseded threads are not cancelled (architecture review: minor, not a rework item); set clone stays on the UI thread like sort.
- Review item 4 `query_id` recompute not tested separately.

KANBAN-DONE F-13
