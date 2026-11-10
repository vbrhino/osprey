# P-08 — Worker: answer Definition and LoadCatalog

You implement card P-08 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-08-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Replace the placeholder arms with calls to `catalog::definition` and `catalog::catalog`.
Live tests (`tests/live.rs`, `#[ignore]`) read `MSSQL_TEST_HOST`, `MSSQL_TEST_PORT`, `MSSQL_TEST_PASSWORD`
(user `sa`), like the existing ones. You may not run them; the overseer does.

## Boundaries
`src/db/worker.rs` (two arms), `tests/live.rs`.

## Acceptance criteria
- [ ] `Definition` → `Definition { request_id, text }` or `DefinitionFailed`; not connected → `DefinitionFailed("not connected")`
- [ ] `LoadCatalog { database }` → `Catalog { database, objects }`; an error sends nothing but is not silent: it becomes `UseFailed { database, message }` (shown in the status line)
- [ ] live: on `mssql_ui_live` (created as in N-09) the definition of `dbo.t` contains `CREATE TABLE [dbo].[t]` and `[id] INT NOT NULL`; a view `dbo.v` (created by the test) returns its `CREATE VIEW` text; the catalog contains `dbo.t` with columns `id`, `name` in order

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
# P-08 review — test-coverage r1

Findings:

- tests/live.rs:1650 (`a_database_answers_its_objects_with_their_columns_in_declared_order`) — columns `id`,`name` are also alphabetical order; a catalog query that sorts by column name (or loses `column_id` ordering) still passes — AC "columns `id`, `name` in order" is not proven. Create the table (or a second one, e.g. `dbo.o (b int, a int)`) with declared order != alphabetical and assert it.
- tests/live.rs (definition test) — no test of `DefinitionFailed` with a live connection (unknown object → `not found: ...`). The AC's `Err` → `DefinitionFailed { request_id, message }` arm in worker.rs:~300 is only covered for "not connected"; a bug that maps `Err` to something else (wrong request_id, swallowed, `Definition` with empty text) goes unseen. Add a live case for `dbo.no_such_object` asserting `DefinitionFailed` with the same request_id.
- tests/live.rs:1650 — catalog test asserts only `dbo.t`; it never checks the answer is for the asked database beyond the echoed `database` field. Session sits in tempdb, so an unqualified query would be caught only if tempdb lacks `dbo.t`; fine today, but nothing else asserts `dbo.v` is a `View` kind. Minor; optional.




