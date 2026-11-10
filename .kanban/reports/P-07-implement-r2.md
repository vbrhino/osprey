# P-07 — implement r2

Round 2: the three r1 reviews all said *rework*. Every finding counted toward a verdict is fixed.
Only `src/db/catalog.rs` touched. Commit `f853ffc` (on top of r1 `7f84c98`).

## Findings fixed

| # | Finding (seat) | Fix |
|---|---|---|
| 1 | `sys.objects.type` is `nchar(2)`: the server sends `"U "`, `"V "`, `"P "`, so `kind_for_code` found nothing and `catalog` failed with `unknown object type: U ` on every real database (architecture **and** code-guidelines) | `catalog_query` selects `RTRIM(o.type)`; the fold also does `code.trim()` before mapping, so a padded code can never reach `kind_for_code` from any source. Covered by `every_type_code_folds_to_an_object_of_its_own_kind` (padded codes) and `an_unknown_type_code_fails_the_catalog` (`"S "` → `unknown object type: S`) |
| 2 | Per-row allocation: `schema`, `name`, `code` owned on every (object, column) row (code-guidelines) | rows are decoded into a private `CatalogRow<'a>` borrowing `&str` from the `Row`; `to_owned()` happens only when a new `CatalogObject` starts. Getter split: `text_at` (borrowed) → `text` / `text_opt` / `required` |
| 3 | `definition` returned `Ok("")` when the server withholds the source (encrypted module, CLR, no `VIEW DEFINITION`) (code-guidelines) | `text_opt` + `Err("no definition: [s].[o]")`; `not found` and `no definition` both name the object through the new `qualified` helper |
| 4 | `let rows = rows(…)` shadowed the helper (code-guidelines) | helper renamed `first_result` |
| 5 | The fold had no running test (test-coverage) | fold extracted as `fold_catalog(impl IntoIterator<Item = Result<CatalogRow, String>>)`; `catalog` only decodes rows into it. New test feeds: two column rows of one table (one object, columns in order), a procedure's `None` column (→ `columns` empty, not an empty `Item`), `dbo.orders` then `sales.orders` (not merged), and asserts input order |
| 6 | Reverse type-code mapping untested (test-coverage) | `every_type_code_folds_to_an_object_of_its_own_kind`: all nine codes → Table/View/Procedure/Function |
| 7 | Select-list order not asserted while `catalog` reads by index (test-coverage) | `assert!(sql.starts_with("SELECT s.name, o.name, RTRIM(o.type), c.name,"))` |
| 8 | AC message `not found: [s].[o]` untested (test-coverage) | `a_missing_object_is_reported_by_its_quoted_name` asserts `not found: [dbo].[a]]b'c]` |

Also reused: `qualified(schema, object)` now builds the three-part parameter of `definition_query` **and**
the `Columns` node, so the parameter and the messages cannot drift apart.

## Tests

15 in `db::catalog` (was 11): + `catalog_rows_fold_into_one_object_per_schema_and_name`,
`every_type_code_folds_to_an_object_of_its_own_kind`, `an_unknown_type_code_fails_the_catalog`,
`a_missing_object_is_reported_by_its_quoted_name`; `catalog_query_…` extended.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt --check` clean, clippy `Finished` with no warnings, `254 passed; 0 failed; 3 ignored`
(lib), `2 passed` (example), `22 ignored` (`tests/live.rs`). No server touched (port 1433 untouched).

## Left open

- **`OBJECT_DEFINITION` reads the session's database** (architecture r1, flagged for the overseer, not
  counted toward its verdict). The AC prescribes `OBJECT_DEFINITION(OBJECT_ID(@P1))` verbatim, so r2 keeps
  it; scripting an object in a database other than the connection's current one answers NULL. With fix #3
  that is now an explicit `no definition: [s].[o]` instead of an empty script. Correct fix needs a card
  change: `LEFT JOIN {db}.sys.sql_modules m ON m.object_id = o.object_id` and `m.definition` in the ELSE.
- The SQL of both queries is still unexecuted here: `tests/live.rs` has no `catalog`/`definition` case and
  P-08 owns the live test (code-guidelines r1 asked for one; it belongs to P-08's AC, and this card's
  boundary is `src/db/catalog.rs`).
- `STRING_AGG … WITHIN GROUP` needs SQL Server 2017+; separators are literals, newlines are prefixed per
  line, so no non-constant separator is relied on.
- System objects are not filtered (`is_ms_shipped`), consistent with N-06's object queries.

KANBAN-DONE P-07
