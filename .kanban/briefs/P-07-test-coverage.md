# Review brief P-07 — facet: test-coverage

You review ONE facet of card P-07. You do not fix anything; you do not commit.

## The card
## Story

As the editor and the explorer, I want the source of an object and one list of every object with its columns, so that go-to-definition, scripting, completion and quick search work from the server's own catalog.

## Scope

- `src/db/catalog.rs`: `CatalogObject`, `definition_query`, `catalog_query`, `definition`, `catalog`, tests

## Out of scope

- sending (P-04, P-08)
- caching (the UI)

## Acceptance criteria

- [ ] `definition_query` for a view, procedure or function returns `OBJECT_DEFINITION(OBJECT_ID(@P1))` with `@P1` = `[db].[schema].[object]`
- [ ] for a table it returns `CREATE TABLE [schema].[name] (` + one line per column (name, type as in the `Columns` detail, `NULL`/`NOT NULL`) + a `CONSTRAINT [pk] PRIMARY KEY (cols)` line when there is a primary key + `);` built in SQL (`STRING_AGG … WITHIN GROUP (ORDER BY column_id)`)
- [ ] the kind is decided in SQL from `sys.objects.type` (`U` → table); an unknown object returns no row and `definition` fails with `not found: [s].[o]`
- [ ] `catalog_query` returns one row per (object, column) for kinds `U V P PC FN IF TF FS FT`, ordered by schema, object, `column_id`; procedures have one row with NULL column
- [ ] `catalog` folds the rows into `CatalogObject`s in that order
- [ ] names reach the SQL only through `quote_ident` or parameters (test with `a]b'c;`)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
