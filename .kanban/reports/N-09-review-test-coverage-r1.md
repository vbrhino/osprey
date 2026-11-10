# N-09 review — test-coverage, r1

Scope: `git diff build...HEAD` (src/db/worker.rs, tests/live.rs). `cargo test -q` green; live tests not run (no MSSQL_TEST_* env).

## Findings

- tests/live.rs:679 (`a_database_shows_its_schemas_its_tables_and_their_columns_in_order`) — `create_live_database` leaves the connection *in* `mssql_ui_live` (USE at :153), so every Explore runs with session db = target db. The bug the test's own comment names ("one reading the session's database instead shows the schemas of master") would pass: a Schemas/Objects/Columns query that drops the `[db].` prefix returns the same `dbo`/`t`/`id,name`. The unit tests in catalog.rs check the SQL text, not that the server reads the named database. Fix: after `create_live_database`, `use_database(&worker, "master")` (or tempdb) before the three Explores.
- src/db/worker.rs:208 (`Err(message) => ExploreFailed`) — AC1 "an error → `ExploreFailed` with the message" has no test. Only the not-connected arm is covered (worker.rs:572). An implementation that swallowed the error as `Explored { items: [] }`, or replied with a fixed message, passes every test. Fix: live test `Explore { node: Schemas { database: "mssql_ui_no_such_db" } }` → `ExploreFailed { request_id, node, message }` with matching id/node and non-empty message naming the server error. Then a follow-up command (e.g. `database_of`) to show the connection still works after the failure.
- tests/live.rs:646 (`exploring_leaves_the_connection_in_the_database_it_was_in`) — explores only `Node::Databases`. That is a server-level `sys.databases` query that cannot move the context under any plausible implementation. The node that could (a `USE`-based or `[db].`-qualified one — the case the comment describes: "reads databases other than the current one") is never explored here. Fix: in tempdb, explore `Schemas { database: "master" }` (and/or `Columns` in another db), then assert silence and `database_of == "tempdb"`.

VERDICT: rework
KANBAN-DONE N-09
