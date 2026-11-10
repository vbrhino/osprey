# P-07 — implement r1

## Changed

`src/db/catalog.rs` only (+216 / −11), commit `7f84c98`.

| Item | What it is |
|---|---|
| `CatalogObject` | `schema`, `name`, `kind`, `columns: Vec<Item>` — public, per architecture |
| `definition_query(database, schema, object)` | one row, one column: `CASE WHEN o.type = 'U'` → a `CREATE TABLE` built in SQL, else `OBJECT_DEFINITION(OBJECT_ID(@P1))`; `@P1` = `[db].[schema].[object]`, located with `o.object_id = OBJECT_ID(@P1)` and filtered to the nine listed type codes |
| table script | `CREATE TABLE [s].[o] (` + `STRING_AGG(CHAR(10) + QUOTENAME(c.name) + ' ' + UPPER(<column detail>), '') WITHIN GROUP (ORDER BY c.column_id)` + `CASE WHEN pk.line IS NULL THEN '' ELSE CHAR(10) + pk.line END` + `CHAR(10) + ');'`; the PK line is an `OUTER APPLY` over `sys.indexes`/`index_columns`/`columns` (`is_primary_key = 1`) → `CONSTRAINT [pk] PRIMARY KEY ([a], [b])` in `key_ordinal` order |
| `catalog_query(database)` | `SELECT s.name, o.name, o.type, c.name, <detail>` from `sys.objects` ⋈ `sys.schemas` with `LEFT JOIN` on `sys.columns`/`sys.types` (so procedures/functions without a return row keep one row with NULL column), `o.type IN ('U','V','P','PC','FN','IF','TF','FS','FT')`, `ORDER BY s.name, o.name, c.column_id` |
| `definition` | runs the query; no row → `Err("not found: [s].[o]")` |
| `catalog` | folds consecutive rows of one (schema, name, kind) into one `CatalogObject`; unknown type code → `Err("unknown object type: <code>")` |
| private helpers | `kind_for_code` (reverse of `ObjectKind::type_codes`), `rows` (shared query/param/first-result-set path now also used by `children`), `text_opt`; `text` now delegates to it |

The `Columns` node and the table script share the `COLUMN_DETAIL` const (already factored by N-06); the
table script wraps it in `UPPER`, so the type text is identical and upper case there.

## Tests (all pure, in the existing `mod tests`)

- `definition_query_scripts_a_table_from_its_columns_and_primary_key` — a table has no
  `OBJECT_DEFINITION`: the script must carry the columns in `column_id` order, the type text, the PK
  line only when there is a PK, and the closing `);`.
- `definition_query_locates_one_object_by_a_three_part_parameter` — `OBJECT_ID` without the database
  part resolves in the session's database; the kind must be decided in the SQL `CASE`, not in Rust.
- `catalog_query_keeps_objects_without_columns_and_orders_by_object_then_column` — an inner join on
  columns drops procedures; an `ORDER BY` without `column_id` interleaves columns.
- `odd_names_reach_the_server_bracketed_or_as_parameters_only` — extended with `definition_query`
  (7 bracketed `[db].sys` occurrences, three-part parameter) and `catalog_query` (4); the raw name
  `odd]'b;c` appears nowhere in either statement.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `250 passed; 0 failed; 3 ignored` (lib), `2 passed`
(bench_ingest example), `22 ignored` (tests/live.rs). 11 tests in `db::catalog`.

## Left open

- The SQL of both new queries is unexecuted: the live test is P-08 (no connection made here, port 1433
  untouched). `STRING_AGG … WITHIN GROUP` needs SQL Server 2017+; the separator is a literal and the
  newline is prefixed to each line, so no non-constant separator is relied on.
- The fold in `catalog` (row order, NULL column for procedures) is only covered by the live test in P-08;
  a pure test would need a `tiberius::Row`.
- An encrypted view/function answers `OBJECT_DEFINITION` as NULL → `definition` returns `""`, not an
  error; the server gives nothing more to report.
- System objects are not filtered out (`is_ms_shipped`), consistent with N-06's object queries.

KANBAN-DONE P-07
