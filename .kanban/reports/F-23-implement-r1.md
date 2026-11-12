# F-23 implement r1

## Changed
- `src/model/schema_diff.rs` (new): `compare(left, right, ignore_whitespace)` -> `Difference` (only left / only right / different) with `DiffLine` line diff (prefix/suffix trim + LCS, fallback past 4M cells). Pairs by schema+name+kind, case-insensitive. Tests: changed proc, whitespace on/off, column type change, one-sided objects, kind mismatch, 5 000 objects < 5 s, huge rewrite fallback.
- `src/db/catalog.rs`: `SchemaObject`, `schema_query`, `schema` (module source or one line per table column, one query).
- `src/db/protocol.rs`, `src/db/worker.rs`: `Command::ReadSchema`, `Event::Schema` / `SchemaFailed` (outside listed boundaries but required to read through the DB thread; same pattern as `Search`).
- `src/ui/schema_compare.rs` (new): "Compare schemas" window (connection + database per side, Compare, Ignore whitespace, difference list, coloured diff).
- `src/ui/app/schema_compare.rs` (new), `src/ui/app.rs`, `src/ui/app/view.rs`, `src/ui/session.rs`, `src/ui/mod.rs`, `src/model/mod.rs`: wiring; File > "Compare schemas…".
- Tests: `src/ui/app/tests/schema_compare.rs` (reads sent per side + listing; failed read told), `tests/live.rs` (`schema_read_returns_view_source_and_table_columns`, passes on 127.0.0.1:14330).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green. Live test green.

## Left open
- Database per side is a picker from the tree's listed databases, or a text box when none are listed.
- Architecture.md has no signatures for F-23; public API chosen minimal (not added to architecture.md).

KANBAN-DONE F-23
