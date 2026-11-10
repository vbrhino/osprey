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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# P-07 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/catalog.rs`. No `Cargo.toml`, `mod.rs`, `lib.rs` or other module changes. Public items (`CatalogObject`, `definition_query`, `catalog_query`, `definition`, `catalog`) match the signatures in `.kanban/architecture.md:298-305` exactly. No new traits or generics; the private `rows` helper is a shared extraction used by `children`, `definition` and `catalog`, not over-engineering. No threading surface touched (async fns on the DB thread's client; no channels, no shared state). `cargo fmt --check`, `clippy -D warnings` and `cargo test` (250 passed) are green.

## Findings

- `src/db/catalog.rs:240` + `:328` — `catalog_query` selects `o.type` raw; `sys.objects.type` is `char(2)`, so the server sends `"U "`, `"V "`, `"P "` (space-padded). `kind_for_code` compares against `"U"`, `"V"`, `"P"` and returns `None`, so `catalog` fails with `unknown object type: U ` on any database holding a table, view or plain procedure — i.e. every real database. The architecture contract of `catalog` ("every table, view, procedure and function … with columns") is never met; P-08 and the completion/quick-search consumers get an error instead of a catalog. Fix: `RTRIM(o.type)` in the query (or `.trim()` before `kind_for_code`), plus a unit test that feeds a padded code to `kind_for_code`. No SQL-text test can catch this; that is why it slipped.
- `src/db/catalog.rs:205` — `OBJECT_DEFINITION(OBJECT_ID(@P1))` with a three-part name: `OBJECT_ID` resolves in `[db]`, but `OBJECT_DEFINITION(id)` reads the *session's current* database. When the explorer scripts a view/procedure in a database other than the connection's current one, it returns NULL (→ empty string, since `text` maps NULL to `""`) or the source of an unrelated object sharing that id. The AC literally prescribes this expression, so this is a card-spec gap rather than an implementer error; `{db}.sys.sql_modules.definition` joined on `o.object_id` would be correct and stays within one file. Flag for the overseer; not counted toward the verdict.




### code-guidelines
# P-07 review — code-guidelines — round 1

Scope: `git diff build...HEAD` (only `src/db/catalog.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all green (250 passed). No `#[allow(..)]` added.

## Findings

- `src/db/catalog.rs:299` + `:327` — **defect** — `sys.objects.type` is `char(2)`, so the server sends `'U '`, `'V '`, `'P '` space-padded; `text(row, 2)` keeps the padding and `kind_for_code("U ")` finds nothing, so `catalog` fails with `unknown object type: U ` on any database holding a table, view or plain procedure. (`definition_query` is unaffected: `o.type = 'U'` / `IN (…)` compare with trailing-space semantics in SQL.) No test catches it: the unit tests check SQL text only and `tests/live.rs` has no catalog/definition case. Fix: `RTRIM(o.type)` in `catalog_query`, or trim in Rust — and add a live test for `catalog` and `definition`.
- `src/db/catalog.rs:297-299` — needless allocation per row — `schema`, `name` and `code` are each turned into an owned `String` for every (object, column) row; `code` is only looked up and dropped, and `schema`/`name` are dropped on every row that continues the previous object. The catalog of a large database is tens of thousands of rows. Borrow with `row.try_get::<&str, _>` and call `to_owned()` only when pushing a new `CatalogObject`; the borrowed code also takes the `.trim()` from the finding above.
- `src/db/catalog.rs:280-283` — `text` maps SQL NULL to `""`, so `OBJECT_DEFINITION` returning NULL (encrypted module, CLR `PC`/`FS`/`FT`, no `VIEW DEFINITION` permission) makes `definition` return `Ok("")` instead of an error; the caller cannot tell "no source" from "empty source". Use `text_opt` and fail with a message (e.g. `no definition: [s].[o]`).
- `src/db/catalog.rs:258`, `:278`, `:293` — `let rows = rows(client, …)` shadows the helper fn `rows` with a local of the same name; compiles, but reads ambiguously. Name the helper `first_result` (or similar).

## Verdict

The first finding makes `catalog` unusable against a real server; that and the per-row allocations sit on the same three lines and are fixed together.





### test-coverage
# P-07 — review test-coverage r1

Scope: `git diff build...HEAD` (`src/db/catalog.rs`). `cargo test -q --lib catalog`: 11 passed.

## Findings

- `src/db/catalog.rs:288-323` (`catalog`) — the fold (AC "`catalog` folds the rows into `CatalogObject`s in that order") has no running test. The brief defers it to the P-08 live test, but that test is `#[ignore]` and only checks one table `dbo.t` with two columns. Nothing checks any of these bugs: a procedure's NULL-column row pushed as an empty `Item`; rows of two objects with the same name in different schemas, or of different kinds, merged; a new object started for every column row; objects reordered. Fix: extract the fold as a pure fn over decoded rows, e.g. `fold_catalog(impl IntoIterator<Item = (String, String, ObjectKind, Option<Item>)>) -> Vec<CatalogObject>`, with `catalog` decoding `Row`s into it. Test it with: a table with 2 columns, a procedure with a `None` column (→ `columns` empty), `dbo.x` followed by `sales.x`, and a check that input order is kept. This matches the "a pure test would need a `tiberius::Row`" note: decode first, then fold.
- `src/db/catalog.rs:327` (`kind_for_code`) — the reverse mapping from type code to kind is untested. If `PC`/`FS`/`FT`/`IF`/`TF` mapped to the wrong kind, or an unknown code failed to be rejected, completion would get wrong kinds and no test would fail. A small table test for all nine codes plus `"S"` → `None` covers it, or it can go into the fold test above.
- `src/db/catalog.rs:240` / test `catalog_query_keeps_objects_without_columns…` (l.509) — the select list order `s.name, o.name, o.type, c.name, <detail>` is not asserted. `catalog` reads by index (0..4), so swapping `o.type` and `c.name` in the query breaks every row with nothing to catch it. Assert the `SELECT s.name, o.name, o.type, c.name,` prefix.
- `src/db/catalog.rs:282` (`definition`) — the AC "an unknown object … fails with `not found: [s].[o]`" has no test. That covers both the message and its quoting of an odd name (`[odd]]'b;c]`). P-08's live AC doesn't cover an unknown name either. Extract the message (or the `Option<Row>` → `Result` step) and assert `not found: [dbo].[a]]b]`.

The query-builder tests (`definition_query_*`, `catalog_query_*`, the extended odd-names test) each catch a plausible bug: a missing three-part name, the kind decided in Rust instead of SQL, an INNER JOIN dropping procedures, a missing `column_id` in the ORDER BY, raw names reaching the SQL text. No redundant or trivia tests.



