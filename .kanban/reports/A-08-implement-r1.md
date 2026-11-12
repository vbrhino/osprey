# A-08 implement r1

## Changed
- `src/store/db.rs`: migration 5 rebuilds `db_settings` as `(profile_id, database, confirm_writes)`; panel rows (server_name '') move to profile_id 0; server-keyed database rows are dropped (no profile can be derived from a server name). Version tests 4 -> 5, new v4 migration test.
- `src/store/settings.rs`: `confirm_writes(profile_id, &str)`, `set_confirm_writes(profile_id, &str, on)`; lookup is case-insensitive (`USE PROD` finds `prod`). Panels use profile_id 0.
- `src/ui/app/run.rs`: store calls keyed by profile id; `gate_for` judges a SQL script piece by piece on the database each piece runs in (stored or environment default for a database not yet visited); actual-plan path uses `gate_for`.
- `src/ui/app/script_pieces.rs` (new, `mod` line in `src/ui/app.rs`): cuts a script at `USE` (holds across GO; `OPTION (USE HINT …)` ignored).
- Tests: two acceptance tests in `src/ui/app/tests/gate.rs`, `script_pieces` unit tests, existing tests moved to the new signatures.

## Deviation
Architecture.md signatures `confirm_writes(&DbKey)` / `set_confirm_writes(&DbKey, ..)` changed to `(profile_id, &str)` as the card requires. `architecture.md` (outside boundary) still shows the old form and the `db_settings` columns.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1306 lib tests pass).

## Notes
- History and favourites stay server-keyed (`DbKey`), as allowed.
- Existing per-server confirm settings are not migrated; Acceptance/Production re-default to on, other environments to off.

KANBAN-DONE A-08
