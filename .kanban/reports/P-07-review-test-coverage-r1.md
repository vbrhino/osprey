# P-07 — review test-coverage r1

Scope: `git diff build...HEAD` (`src/db/catalog.rs`). `cargo test -q --lib catalog`: 11 passed.

## Findings

- `src/db/catalog.rs:288-323` (`catalog`) — the fold (AC "`catalog` folds the rows into `CatalogObject`s in that order") has no running test. The brief defers it to the P-08 live test, but that test is `#[ignore]` and only checks one table `dbo.t` with two columns. Nothing checks any of these bugs: a procedure's NULL-column row pushed as an empty `Item`; rows of two objects with the same name in different schemas, or of different kinds, merged; a new object started for every column row; objects reordered. Fix: extract the fold as a pure fn over decoded rows, e.g. `fold_catalog(impl IntoIterator<Item = (String, String, ObjectKind, Option<Item>)>) -> Vec<CatalogObject>`, with `catalog` decoding `Row`s into it. Test it with: a table with 2 columns, a procedure with a `None` column (→ `columns` empty), `dbo.x` followed by `sales.x`, and a check that input order is kept. This matches the "a pure test would need a `tiberius::Row`" note: decode first, then fold.
- `src/db/catalog.rs:327` (`kind_for_code`) — the reverse mapping from type code to kind is untested. If `PC`/`FS`/`FT`/`IF`/`TF` mapped to the wrong kind, or an unknown code failed to be rejected, completion would get wrong kinds and no test would fail. A small table test for all nine codes plus `"S"` → `None` covers it, or it can go into the fold test above.
- `src/db/catalog.rs:240` / test `catalog_query_keeps_objects_without_columns…` (l.509) — the select list order `s.name, o.name, o.type, c.name, <detail>` is not asserted. `catalog` reads by index (0..4), so swapping `o.type` and `c.name` in the query breaks every row with nothing to catch it. Assert the `SELECT s.name, o.name, o.type, c.name,` prefix.
- `src/db/catalog.rs:282` (`definition`) — the AC "an unknown object … fails with `not found: [s].[o]`" has no test. That covers both the message and its quoting of an odd name (`[odd]]'b;c]`). P-08's live AC doesn't cover an unknown name either. Extract the message (or the `Option<Row>` → `Result` step) and assert `not found: [dbo].[a]]b]`.

The query-builder tests (`definition_query_*`, `catalog_query_*`, the extended odd-names test) each catch a plausible bug: a missing three-part name, the kind decided in Rust instead of SQL, an INNER JOIN dropping procedures, a missing `column_id` in the ORDER BY, raw names reaching the SQL text. No redundant or trivia tests.

VERDICT: rework
KANBAN-DONE P-07
