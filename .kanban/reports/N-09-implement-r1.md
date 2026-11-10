# N-09 — implement r1

Commit `010f4da` on branch of this worktree (`N-09: Worker: answer Explore with catalog children`).

## Changed

- `src/db/worker.rs`
  - `Explore` arm: no connection → `ExploreFailed { request_id, node, "not connected" }`; otherwise
    `catalog::children(&mut connection.client, &node)` → `Explored { request_id, node, items }`, or
    `ExploreFailed` with the driver/server message. No `report_context` after it (comment says why).
  - import `crate::db::catalog::{self, quote_ident}`; module doc now names the catalog.
  - unit test `explore_without_a_connection_names_the_node_it_could_not_list` (request_id and node
    come back, message is `not connected`).
- `tests/live.rs`
  - helpers `explore`, `children_of` (asserts the answer carries the request id and the node it was
    asked for), `names_of`, `create_live_database`; const `LIVE_DATABASE = "mssql_ui_live"`.
  - `the_databases_node_lists_master`
  - `exploring_leaves_the_connection_in_the_database_it_was_in` — `USE tempdb`, Explore, then silence
    (no `ContextChanged`) and the connection still reads `tempdb`.
  - `a_database_shows_its_schemas_its_tables_and_their_columns_in_order` — creates `mssql_ui_live`
    and `dbo.t (id int not null, name nvarchar(50) null)` on a non-read-only connection when missing,
    then expects schema `dbo`, table `t`, and columns exactly
    `id`/`int not null`, `name`/`nvarchar(50) null` in that order.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt clean (`cargo fmt --check`), clippy clean, `cargo test -q` = 157 passed, 0 failed,
2 ignored (unit/doc), live tests 21 ignored (not run: the brief forbids it; they compile).

## Acceptance criteria

- Explore → Explored / ExploreFailed / `not connected`: done, unit test in `worker.rs`.
- live Databases + `mssql_ui_live` tree walk: written, not run here — overseer runs them.
- no `ContextChanged` after an Explore: arm does not call `report_context`; live test asserts it.

## Open

- Live tests unrun by me; the tree-walk test creates `mssql_ui_live` on the test server and leaves it
  (idempotent: `IF DB_ID(...) IS NULL` / `IF OBJECT_ID(...) IS NULL`). If a leftover `dbo.t` from an
  older schema exists on that server, the column assertion will fail against that old table.
- No live test for a failing Explore (error path): the card covers it with the unit test only.

KANBAN-DONE N-09
