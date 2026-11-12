# F-21 implement r2 (review rework)

## Changed
- `src/sql/script_as.rs`: `script()` restructured (no doubled Exec arm); `create` takes `Option<&ScriptKey>`; fixed docs of `ScriptSubject::Table` and `writable`. New tests: composite PK/FK exact CREATE with PERSISTED and ON UPDATE; DEFAULT VALUES / no-column UPDATE / DELETE / SELECT exact; wrong-object refusals and parameterless EXEC; view test asserts messages.
- `tests/live.rs`: live test adds nchar/varchar(max)/varbinary/time(3) columns, a composite FK, direct asserts on the source subject (identity 5,2, default, PK kind, ON DELETE), INSERT placeholder exclusions.
- `src/ui/app/tests/catalog.rs`: stale and failed script answers.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1235 passed). Live test passes on 127.0.0.1:14330.

## Left open
- Boundary-list gap (protocol/worker/session/mod.rs) and missing architecture.md entries: for the overseer.
- Module cycle sql::script_as <-> db::catalog (quote_ident) and `push_str(&format!)` taste: left.
- Menu still offers table scripts on views (they answer "needs a table"); explorer does not know table vs view.
- Shared `definition_id` counter kept.

KANBAN-DONE F-21
