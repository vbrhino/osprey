# P-07 — review test-coverage r2

Scope: `git diff 7f84c98..HEAD` (commit `f853ffc`). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`: clean; `cargo test -q --lib catalog`: 15 passed.

## r1 findings

| r1 finding | Status |
|---|---|
| `catalog` fold untested | Fixed: `fold_catalog` is pure; `catalog_rows_fold_into_one_object_per_schema_and_name` would catch a new object per column row, a NULL-column procedure becoming an empty `Item`, `dbo.orders` merging with `sales.orders`, and reordering. |
| `kind_for_code` untested | Fixed: `every_type_code_folds_to_an_object_of_its_own_kind` covers all nine codes, padded as the server sends them; `an_unknown_type_code_fails_the_catalog` covers `S`. |
| select list order not asserted | Fixed: `starts_with("SELECT s.name, o.name, RTRIM(o.type), c.name,")`. |
| `not found: [s].[o]` untested | **Not fixed** — see below. |

## Findings

- `src/db/catalog.rs:669-675` (`a_missing_object_is_reported_by_its_quoted_name`) — the test builds the message itself (`format!("not found: {}", qualified(...))`) and so only tests the private helper `qualified`. `definition` (`src/db/catalog.rs:279-280`) formats its own string. If it changed to `format!("missing: {name}")`, to `quote_ident(object)` alone, or to `text(row, 0)`, this test would still pass. The AC "an unknown object … fails with `not found: [s].[o]`" still has no test that fails when it breaks. Fix: move the row-to-result step out of `definition` into a pure fn that `definition` calls, e.g. `fn definition_text(first: Option<Option<&str>>, schema, object) -> Result<String, String>`. Test it for no row → `not found: [dbo].[a]]b'c]`, for a NULL source → `no definition: …` (the new branch `f853ffc` added, also untested), and for text → `Ok`.

VERDICT: rework
KANBAN-DONE P-07
