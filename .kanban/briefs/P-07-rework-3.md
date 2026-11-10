# P-07 — Catalog: object definitions and the completion catalog

You implement card P-07 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-07-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Extend `src/db/catalog.rs` with the definition and completion-catalog queries of `.kanban/architecture.md`.

## Constraints
- Reuse the column-detail SQL of `Columns` (factor it into a private `const` or fn); the table script uses
  the same type text in upper case.
- `catalog`: rows `(schema, object, type, column, detail)`; fold consecutive rows of one object.
- Pure tests for both queries; the live test is in P-08.

## Pointers
- `src/db/catalog.rs` (N-06's queries).

## Boundaries
Only `src/db/catalog.rs`.

## Acceptance criteria
- [ ] `definition_query` for a view, procedure or function returns `OBJECT_DEFINITION(OBJECT_ID(@P1))` with `@P1` = `[db].[schema].[object]`
- [ ] for a table it returns `CREATE TABLE [schema].[name] (` + one line per column (name, type as in the `Columns` detail, `NULL`/`NOT NULL`) + a `CONSTRAINT [pk] PRIMARY KEY (cols)` line when there is a primary key + `);` built in SQL (`STRING_AGG … WITHIN GROUP (ORDER BY column_id)`)
- [ ] the kind is decided in SQL from `sys.objects.type` (`U` → table); an unknown object returns no row and `definition` fails with `not found: [s].[o]`
- [ ] `catalog_query` returns one row per (object, column) for kinds `U V P PC FN IF TF FS FT`, ordered by schema, object, `column_id`; procedures have one row with NULL column
- [ ] `catalog` folds the rows into `CatalogObject`s in that order
- [ ] names reach the SQL only through `quote_ident` or parameters (test with `a]b'c;`)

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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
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



