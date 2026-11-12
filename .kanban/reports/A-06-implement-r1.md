# A-06 implement r1

Changed `src/sql/readonly.rs`:
- DENIED_WORDS += ADD, GOTO, OPEN, QUERYTRACEON, RAISERROR, READCOMMITTEDLOCK, REPEATABLEREAD, REVERT, THROW, WAITFOR, WHILE (list kept sorted). `ADD` covers `ADD SIGNATURE` (reserved word; `ALTER … ADD` already refused).
- `check_proc`: info proc followed by `.` is refused (names `.`): `sp_help.evil_proc`, `sp_tables.dbo.evil`, `sys.sp_help.x`.
- `DEADLOCK_PRIORITY` removed from SET_OPTIONS.
- Tests: 4 new (control flow/escapes, lock/trace hints, dotted proc, deadlock priority); `unknown_statement_starts_are_refused` now uses `IF`/`RETURN` since WAITFOR/OPEN hit the deny list first.

Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1048 lib tests pass).
Open: no bundled diagnostic scripts found/checked beyond existing allowed cases.

KANBAN-DONE A-06
