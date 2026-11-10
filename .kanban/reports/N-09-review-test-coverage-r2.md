# N-09 review — test-coverage, r2

Scope: delta 010f4da..1bc5eb0 (tests/live.rs only). `cargo fmt --check`, clippy `-D warnings`, `cargo test -q` green; live tests compile, not run (no MSSQL_TEST_* env).

## r1 findings

- Session db = target db in `a_database_shows_…` — fixed. Connection moves to tempdb after `create_live_database` (tests/live.rs:707); an unqualified Objects/Columns query would find no `dbo.t` in tempdb and fail.
- Error arm untested — fixed. `exploring_a_database_that_is_not_there_fails_with_the_server_words` (tests/live.rs:646) asserts `ExploreFailed` with request id 9, the same node, and a message naming the database (catches empty `Explored` and fixed message), then that the connection still answers in the same database.
- No-context test explored only `Databases` — fixed. It now explores `Schemas { master }` from tempdb (tests/live.rs:678), asserts silence and `database_of == "tempdb"`; a `USE`-based query fails it.

## New defects

None. Helper refactor (`children_of` → `&[Item]`, `names_of` → `Vec<&str>`) keeps the id/node asserts.

VERDICT: accept
KANBAN-DONE N-09
