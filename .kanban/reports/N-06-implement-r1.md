# N-06 — implement report (round 1)

## Changed

- `src/db/catalog.rs` (only file, +349): `ObjectKind`, `Node`, `Item`, `quote_ident`,
  `children_query`, `children`, `#[cfg(test)] mod tests` (8 tests). Public signatures exactly as
  `.kanban/architecture.md`; private helpers `KINDS`, `COLUMN_DETAIL`, `ObjectKind::type_codes`,
  `type_codes_in`.

## The four queries

| Node | Query | Params |
|---|---|---|
| `Databases` | `SELECT name, state_desc AS detail FROM sys.databases WHERE HAS_DBACCESS(name) = 1 ORDER BY name` | — |
| `Schemas { database }` | `SELECT s.name, CAST(N'' AS nvarchar(max)) AS detail FROM [db].sys.schemas s WHERE EXISTS (SELECT 1 FROM [db].sys.objects o WHERE o.schema_id = s.schema_id AND o.type IN (all nine codes)) ORDER BY s.name` | — |
| `Objects { database, schema, kind }` | `… FROM [db].sys.objects o JOIN [db].sys.schemas s ON s.schema_id = o.schema_id WHERE s.name = @P1 AND o.type IN (kind codes) ORDER BY o.name` | `[schema]` |
| `Columns { database, schema, object }` | `SELECT c.name, CAST(t.name + … AS nvarchar(max)) AS detail FROM [db].sys.columns c JOIN [db].sys.types t ON t.user_type_id = c.user_type_id WHERE c.object_id = OBJECT_ID(@P1) ORDER BY c.column_id` | `[db].[schema].[object]` |

- Kind codes: `U` / `V` / `P, PC` / `FN, IF, TF, FS, FT`; the schema filter uses all nine.
- Schema is matched by name through `[db].sys.schemas`, **not** `SCHEMA_ID(@P1)`: `SCHEMA_ID` resolves in
  the session's database, which is wrong for a cross-database tree. `OBJECT_ID` is the exception the brief
  names — a three-part name resolves in the named database.
- Detail expression: `max_length` for `char varchar binary varbinary`, `max_length / 2` for
  `nchar nvarchar`, `-1` → `(max)`, `(precision,scale)` for `decimal numeric`, then ` null` / ` not null`.
  Whole expression wrapped in `CAST(… AS nvarchar(max))`; the empty details are `CAST(N'' AS nvarchar(max))`.
- `children`: `client.query(sql.as_str(), params.as_slice())` with `Vec<&dyn ToSql>` built from the
  `Vec<String>`, then `into_first_result()`, rows read with `row.get::<&str, _>(0)` / `(1)` and
  `unwrap_or_default()` (NULL detail → `""`); driver/server errors → `error.to_string()`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `cargo test -q` → 103 passed, 0 failed, 2 ignored (lib),
plus 6 ignored live tests and 2 example tests. The 8 catalog tests all ran and passed. No server was
contacted; the live tests stay `#[ignore]`.

Committed on this branch: `ed1f2d6 N-06: catalog queries for the object explorer` (not pushed).

## Open

- `children` is unexercised until N-09's live test (per the brief); its API was checked against the
  vendored tiberius 0.13.0 source, not a server.
- `row.get::<&str, _>` panics if a column is out of range or not a string — accepted: the queries fix both
  columns as nvarchar, and the brief prescribes this read.
- `Command::Explore` / `Event::Explored` are not in `db/protocol.rs` yet (N-07); nothing calls `children`
  yet, which is why it compiles without a caller.

KANBAN-DONE N-06
