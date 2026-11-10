# N-09 — Worker: answer Explore with catalog children

You implement card N-09 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-09-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Replace the placeholder `Explore` arm in `src/db/worker.rs` with a call to `crate::db::catalog::children`.

## Constraints
- The arm stays a few lines; the logic lives in `catalog.rs`.
Live tests (`tests/live.rs`, `#[ignore]`) read `MSSQL_TEST_HOST`, `MSSQL_TEST_PORT`, `MSSQL_TEST_PASSWORD`
(user `sa`), like the existing ones. You may not run them; the overseer does.

## Pointers
- `src/db/catalog.rs`, `src/db/worker.rs`, `tests/live.rs`.

## Boundaries
`src/db/worker.rs` (the `Explore` arm only), `tests/live.rs`.

## Acceptance criteria
- [ ] `Explore { request_id, node }` → `Explored { request_id, node, items }` from `catalog::children`; an error → `ExploreFailed` with the message; not connected → `ExploreFailed` with `not connected` (unit test)
- [ ] live: `Databases` contains `master`; a database `mssql_ui_live` with table `dbo.t (id int not null, name nvarchar(50) null)`, created by the test on a non-read-only connection if missing, shows schema `dbo`, table `t`, and columns `id`/`int not null`, `name`/`nvarchar(50) null` in that order
- [ ] an `Explore` does not change the context (no `ContextChanged` after it)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# N-09 review — test-coverage, r1

Scope: `git diff build...HEAD` (src/db/worker.rs, tests/live.rs). `cargo test -q` green; live tests not run (no MSSQL_TEST_* env).

## Findings

- tests/live.rs:679 (`a_database_shows_its_schemas_its_tables_and_their_columns_in_order`) — `create_live_database` leaves the connection *in* `mssql_ui_live` (USE at :153), so every Explore runs with session db = target db. The bug the test's own comment names ("one reading the session's database instead shows the schemas of master") would pass: a Schemas/Objects/Columns query that drops the `[db].` prefix returns the same `dbo`/`t`/`id,name`. The unit tests in catalog.rs check the SQL text, not that the server reads the named database. Fix: after `create_live_database`, `use_database(&worker, "master")` (or tempdb) before the three Explores.
- src/db/worker.rs:208 (`Err(message) => ExploreFailed`) — AC1 "an error → `ExploreFailed` with the message" has no test. Only the not-connected arm is covered (worker.rs:572). An implementation that swallowed the error as `Explored { items: [] }`, or replied with a fixed message, passes every test. Fix: live test `Explore { node: Schemas { database: "mssql_ui_no_such_db" } }` → `ExploreFailed { request_id, node, message }` with matching id/node and non-empty message naming the server error. Then a follow-up command (e.g. `database_of`) to show the connection still works after the failure.
- tests/live.rs:646 (`exploring_leaves_the_connection_in_the_database_it_was_in`) — explores only `Node::Databases`. That is a server-level `sys.databases` query that cannot move the context under any plausible implementation. The node that could (a `USE`-based or `[db].`-qualified one — the case the comment describes: "reads databases other than the current one") is never explored here. Fix: in tempdb, explore `Schemas { database: "master" }` (and/or `Columns` in another db), then assert silence and `database_of == "tempdb"`.



