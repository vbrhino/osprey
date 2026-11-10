# N-09 — implement r2

Rework of the test-coverage findings (r1: architecture accept, code-guidelines accept, test-coverage
rework). Commit `1bc5eb0` on this branch.

## Changed

- `tests/live.rs` only (`src/db/worker.rs` untouched — both accepting reviews had no finding there).
  - **finding 1** (`a_database_shows_its_schemas_its_tables_and_their_columns_in_order`): after
    `create_live_database` the test now does `use_database(&worker, "tempdb")` and asserts the
    `ContextChanged`, so all three Explores run with the session in an empty database while the node
    names `mssql_ui_live`. An implementation that drops the `[db].` prefix now fails: tempdb has no
    `dbo` schemas-with-objects, no table `t`, and `OBJECT_ID('dbo.t')` in tempdb answers no columns.
  - **finding 2**: new live test
    `exploring_a_database_that_is_not_there_fails_with_the_server_words` — `Explore { request_id: 9,
    node: Schemas { database: "mssql_ui_no_such_db" } }` → `ExploreFailed` with the same request id,
    the same node and a message naming that database (server 916/4064 text); then `database_of`
    proves the connection still works after the failed catalog query.
  - **finding 3** (`exploring_leaves_the_connection_in_the_database_it_was_in` →
    `exploring_another_database_leaves_the_connection_where_it_was`): from a session in `tempdb` it
    now explores `Schemas { database: "master" }` — a cross-database, `[db].`-qualified node — then
    asserts silence (no `ContextChanged`) and `database_of == "tempdb"`.
  - code-guidelines note (non-blocking): `children_of` returns `&[Item]` borrowed from the event,
    `names_of` returns `Vec<&str>`; no clone per call.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt clean (`cargo fmt --check`), clippy clean (`--all-targets -D warnings`),
`cargo test -q` = 157 passed / 0 failed / 2 ignored (lib), live target 22 tests all ignored (not
run), example 2 passed, doc-tests 0. `cargo test --lib -- explore_without_a_connection` = 1 passed,
so the r1 unit test is in the binary.

Caveat found on the way: the shared `target-dir` (`/Users/rhino/.cache/mssql-ui-target`) handed this
worktree a **stale lib test binary** built from another worktree (167 tests, without the N-09 worker
test, with `store::profiles`/`store::secrets` tests that do not exist on this branch). Cargo called
the fingerprint fresh. I ran `cargo clean -p mssql-ui` and re-ran the whole verification; the numbers
above are from the rebuilt crate. Worth knowing before the live run: build per worktree, or clean
`-p mssql-ui` first.

## Acceptance criteria

- Explore → `Explored` / `ExploreFailed` with the message / `not connected`: unit test in
  `src/db/worker.rs`; the error path now also has a live test (finding 2).
- live `Databases` → `master`, and the `mssql_ui_live` / `dbo` / `t` / `id`,`name` tree walk: written,
  now read from a session in `tempdb`; not run here.
- no `ContextChanged` after an Explore: arm never calls `report_context`; live test asserts it on a
  cross-database node.

## Open

- The 22 live tests are unrun by me (brief forbids it; no `MSSQL_TEST_*` here). The failure-path test
  expects the server's own words to contain `mssql_ui_no_such_db` — if a server words that error
  differently, that assert is the thing to look at.
- `create_live_database` leaves `mssql_ui_live` and `dbo.t` on the test server (idempotent guards);
  a leftover `dbo.t` with a different schema would fail the column assertion.

KANBAN-DONE N-09
