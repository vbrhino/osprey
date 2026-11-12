# F-21 implement r1

## Changed
- `src/sql/script_as.rs` (wired into `src/sql/mod.rs`): `ScriptAs`, `ScriptSubject` and friends, `script()` generator; unit tests (INSERT/UPDATE skip identity/computed/timestamp, CREATE carries PK/defaults/FKs/identity/computed, EXEC lists every parameter with type comment, view = SELECT only).
- `src/db/catalog.rs`: `script_subject()` + queries (columns incl. identity/computed/default, PK, FKs with actions, procedure parameters).
- `src/db/protocol.rs`, `src/db/worker.rs`, `src/ui/session.rs`: `Command::ScriptSubject`, `Event::ScriptSubject{,Failed}` (outside the card boundaries; needed to fetch the data on the DB thread).
- `src/ui/explorer.rs`: `ExplorerAction::ScriptAs`; "Script as" submenu (CREATE/SELECT/INSERT/UPDATE/DELETE on tables and views, EXEC on procedures).
- `src/ui/app.rs`, `src/ui/app/panels.rs`: `script_request` field, `request_script`, `show_script` (new tab titled "<KIND> <name>"; error shown via `definition_error`).
- Tests: `src/ui/app/tests/catalog.rs` (tree action -> tab naming tree database), `tests/live.rs::create_script_recreates_a_table_on_an_empty_database` (live: CREATE script run on an empty DB yields an identical ScriptSubject; INSERT omits identity/computed; EXEC lists params).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1231 unit tests pass).
Live (127.0.0.1:14330): `create_script_recreates_a_table_on_an_empty_database` passes.

## Open
- architecture.md has no F-21 signatures; public items chosen by me.
- `sys.parameters.has_default_value` is only populated by SQL Server for CLR procedures, so T-SQL defaults are not flagged "has default".
- DELETE/CREATE on a view returns an error message ("needs a table") instead of a hidden menu entry.

KANBAN-DONE F-21
