# P-08 — implement report (r1)

Branch `kanban/P-08` (worktree `.worktrees/mssql-ui/P-08`), commit `e95a068` —
`P-08: Worker: answer Definition and LoadCatalog`. `src/db/worker.rs` +83/−18, `tests/live.rs` +165/−1.
Nothing else touched; no `Cargo.toml` change.

## `src/db/worker.rs` — the two arms

| Command | Connected | Not connected |
| --- | --- | --- |
| `Definition { request_id, database, schema, object }` | `catalog::definition` → `Definition { request_id, text }`, or its message in `DefinitionFailed { request_id }` | `DefinitionFailed { request_id, "not connected" }` |
| `LoadCatalog { database }` | `catalog::catalog` → `Catalog { database, objects }`, or its message in `UseFailed { database, message }` | `UseFailed { database, "not connected" }` |

Neither arm runs a context query afterwards: both read a database named in the command and every name
in their query is qualified to it, so the session never moves (same reasoning as `Explore`, noted in
the code). `UseFailed` is the event the app already puts in the status line
(`app.rs`: `cannot use {database}: {message}`), so a catalog that cannot be read is not silent.

Module doc now names the source of an object among what the thread does.

### Unit tests (`mod tests`)

- `definition_without_a_connection_answers_its_own_request` — replaces the placeholder test; AC's
  `DefinitionFailed("not connected")` under the request_id the pane waits on.
- `load_catalog_without_a_connection_names_the_database_it_could_not_read` — the failure of a load
  that has no event of its own still reaches the UI, naming the database.
- `notify_fires_once_per_event` — updated, not new: `LoadCatalog` answered nothing before and answers
  `UseFailed` now, so the queue is 3 events / 3 notifies.

Mutation check (each reverted after):

| Mutation | Result |
| --- | --- |
| `LoadCatalog` not connected → `true` (silent, the old placeholder) | `load_catalog_without_a_connection_names_the_database_it_could_not_read` and `notify_fires_once_per_event` FAILED |
| `Definition` not connected → wrong `request_id`, wrong message | `definition_without_a_connection_answers_its_own_request` FAILED |

## `tests/live.rs` — three live tests (`#[ignore]`, never run here)

Helpers: `definition`, `definition_text`, `load_catalog`, `objects_of` (each asserts the answer carries
the request_id / database it was asked for, like `children_of` does for `Explore`), and
`create_live_view` (replaces `dbo.v` with `CREATE VIEW dbo.v AS SELECT t.id, t.name FROM dbo.t` —
`EXEC`, because `CREATE VIEW` must stand alone in its batch).

- `a_table_and_a_view_answer_the_source_of_the_object_that_was_asked_for` — `dbo.t` contains
  `CREATE TABLE [dbo].[t]` and `[id] INT NOT NULL`; `dbo.v` contains `CREATE VIEW` and `FROM dbo.t`.
- `a_database_answers_its_objects_with_their_columns_in_declared_order` — the catalog of
  `mssql_ui_live` holds `dbo.t` as a `Table` with columns `id`, `name` in that order.
- `a_catalog_that_cannot_be_read_names_the_database_it_failed_to_read` — `LoadCatalog` for a database
  that is not there answers `UseFailed { database, <server message> }`, not nothing.

Both data tests ask from a session in `tempdb`, so only the database in the request can find the
objects — an unqualified query would answer the same names for the wrong reason (the N-09 pattern).

`create_live_database` now takes a process-wide `LIVE_SETUP` mutex: these tests run in parallel against
one server, and four of them (two new, two existing) each check-then-create the same database and
table; without the guard one creates it and the other fails on it already existing. Behaviour of the
helper is unchanged.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt no diff, clippy no warnings, `308 passed; 0 failed; 3 ignored` (lib), examples `2 passed`,
`tests/live.rs` `42 ignored` (39 → 42; never run — no connection to any server, port 1433 untouched).

## Open

- **P-07's `definition_query` builds a `CREATE TABLE` without commas between its columns**
  (`STRING_AGG(CHAR(10) + QUOTENAME(c.name) + …, N'')` — separator `N''`). The AC's two strings are both
  in the text, so the live test passes, but the script is not executable as it stands. Out of P-08's
  boundaries (`db/catalog.rs` is P-07's); flagging it for the overseer.
- Nothing wired: no caller sends `Definition` or `LoadCatalog` yet — the editor (F12), explorer
  (Script definition) and completion/quick search cards (P-16, P-17, P-18).
- A catalog load is not cancel-aware, like `Explore`: a big database blocks the DB thread until it
  answers. Caching is explicitly out of scope for this card (the app's job).

KANBAN-DONE P-08
