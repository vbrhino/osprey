# F-01 implement — round 1

## Changed
- `diagnostics/mssql/activity.sql`: user sessions from `sys.dm_exec_sessions`, LEFT JOIN `sys.dm_exec_requests`, OUTER APPLY `sys.dm_exec_sql_text`, statement by offsets; columns session, login, host, program, database, status, command, wait_type, wait_ms, blocked_by, cpu, reads, open_tx, statement_text, is_me (`@@SPID`). Blocked sessions first. `delta-key: session`.
- `diagnostics/mssql/blocking.sql`: recursive CTE over `blocking_session_id` (heads = blockers not blocked themselves, depth cap 32, `MAXRECURSION 32`), sorted by path so each head precedes its waiters; `chain` = 4 spaces per depth + session id; statement text from `sys.dm_exec_sql_text`, else `sys.dm_exec_input_buffer` (sleeping heads).
- `src/diag/mod.rs` (new; `pub mod diag;` in `src/lib.rs`): `Diagnostic { title, engine, needs, delta_key, text }`, `parse` (header `--`/`#` lines), `load(engine, user_dir)` (bundled via `include_str!` + `<dir>/<engine>/*.{sql|redis|es}` read on every call), `user_dir()` (`<data dir>/diagnostics`), `explain_failure` (`needs <needs>: …` for server codes 297, 300, 229).
- `src/ui/palette.rs`: `Palette::set_diagnostics(titles)`, `PaletteAction::Diagnostic(title)`; rows `Diagnostics: <title>` after the objects, matched with the same tiers, listed while the catalog is empty.
- `src/ui/app/diag.rs` (new): `diagnostic_titles` (reloads from disk when Ctrl+P opens), `open_diagnostic` (new tab bound to the active profile, titled after the script, text set, `self.run` → normal gate), `explain_failure` (rewrites a `QueryFailed` of a tab whose header has `needs`).
- `src/ui/app.rs` (5 lines): `mod diag;`, palette match arm, `set_diagnostics` after `palette.open()`, `explain_failure` at the top of `apply_event`.
- Tests: `src/diag/mod.rs` (bundled scripts pass `Kind::check_read_only`; header fields; `#` header; foreign engine left out; user file listed on next load; only permission errors name `needs`), `src/ui/app/tests/diag.rs` (Ctrl+P → `diag activ` → Enter on a read-only prod profile: tab `Activity`, bound to the profile, no question, `allow_write == false`; permission refusal shows `needs VIEW SERVER STATE`), `tests/live.rs` (activity sees a `WAITFOR DELAY` session and marks only its own row `is_me`; blocking puts the sleeping holder of an `UPDATE` first, waiter indented with `blocked_by`).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (lib 1079 passed, 5 ignored; other suites ok).

Live on 14330: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored --test-threads=1 activity_lists blocking_puts` — 2 passed. Rest of the live suite not re-run (worker untouched).

## Open
- Boundary: `src/ui/app.rs` is outside the listed boundaries; touched for 5 lines (exhaustive `PaletteAction` match, `mod` line, Ctrl+P hook, event hook). Logic lives in `src/ui/app/diag.rs`.
- Public items: architecture.md fixes no `diag` signatures; added `diag::{Diagnostic, parse, load, user_dir, explain_failure}`, plus `Palette::set_diagnostics` and `PaletteAction::Diagnostic` beyond the fixed palette interface. `Palette::show` signature unchanged.
- `needs` detection matches tiberius's `(code: N,` in the message text (`QueryFailed` carries only a string).
- The input buffer of a sleeping head shows its last batch; for a session of this app that is the worker's context probe, not the user's `UPDATE`. Live test asserts presence of text, not the UPDATE.
- App tests read the real `<data dir>/diagnostics/mssql/`; a user script titled `Activity` there would not change the result (bundled first).
- Out of scope, not built: auto-refresh, Compare with previous run, Kill session.

KANBAN-DONE F-01
