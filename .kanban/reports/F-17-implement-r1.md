# F-17 implement r1

## Changed
- `src/sql/params.rs` (new, pure): `parameters(sql)`, `bind(sql, values)`, `paste_binds(log)`; lexer-based, so marks in strings/comments/quoted names are ignored. `?`, `?N`, `:name`, undeclared `@name` (not DECLAREd, not proc-head, not EXEC `@arg =`, not `@@`).
- `src/sql/mod.rs`: `pub mod params`.
- `src/ui/app/params.rs` (new): parameter prompt (values remembered per script, in memory), Paste-with-binds window, `run_with_parameters`.
- `src/ui/app.rs`: fields, routing (`EditorAction::Run` -> `run_with_parameters`; filled text goes through `run`, so the gate sees the final text), window calls.
- `src/ui/editor.rs`: `EditorAction::PasteWithBinds`, button "Paste with binds" (MSSQL tabs only).
- Tests: `src/sql/params.rs` (11), `src/ui/app/tests/params.rs` (4).

## Behaviour
- Values: quoted literals; `NULL` -> NULL; `yyyy-mm-dd` -> `CAST(.. AS date)`; ISO timestamp -> `CAST(.. AS datetime2)`; non-ASCII -> `N'..'`.
- Paste: Hibernate 5/6 bind lines typed by JDBC type (numbers bare, BOOLEAN 1/0, VARCHAR plain, NVARCHAR N''), `<null>`/`null` -> NULL; p6spy line -> its effective statement; too few binds -> error in the window.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1395 lib tests pass).

## Open
- architecture.md has no signatures for F-17; public items are `sql::params::{parameters, bind, paste_binds}` and `EditorAction::PasteWithBinds`.
- Remembered values live for the session only (not in the store).
- Explain does not prompt for parameters; only Run does. Prompt applies to MSSQL tabs only.

KANBAN-DONE F-17
