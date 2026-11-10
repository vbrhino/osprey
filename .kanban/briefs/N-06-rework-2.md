# N-06 — Catalog queries for the object explorer

You implement card N-06 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-06-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/db/catalog.rs` exactly as in `.kanban/architecture.md`.

## Constraints
- `children_query` returns `(sql, params)`; every query selects exactly two `nvarchar` columns
  `name, detail` (cast to `nvarchar(max)` where needed), ordered as the criteria say.
- Cross-database: `FROM {quote_ident(db)}.sys.schemas` etc. (`[db].sys.objects`, `[db].sys.columns`,
  `[db].sys.types`). `OBJECT_ID` with a three-part name works across databases.
- Column detail in SQL: type name; `(n|max)` for `char varchar binary varbinary` (`max_length`, -1 = max),
  `nchar nvarchar` (`max_length / 2`); `(p,s)` for `decimal numeric`; then ` null` / ` not null`.
- `children`: `client.query(sql, &params_as_dyn_tosql)` then `into_first_result()`; read with
  `row.get::<&str, _>(0)`. Check the exact API in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tiberius-0.13.0/src/client.rs` and `src/row.rs`.
- Tests: pure tests of `quote_ident` and `children_query` (SQL contains the quoted db, params as expected,
  injection names stay inside params or brackets). `children` is covered by a live test in N-09.

## Pointers
- `src/db/worker.rs` (the client type, how queries are run).

## Boundaries
Only `src/db/catalog.rs`.

## Acceptance criteria
- [ ] `quote_ident("a]b")` is `[a]]b]`
- [ ] `Databases` lists `sys.databases` the login can access (`HAS_DBACCESS(name) = 1`), detail = `state_desc`, by name
- [ ] `Schemas { database }` lists schemas of that database holding at least one table, view, procedure or function, by name; the database name appears only via `quote_ident`
- [ ] `Objects` lists one kind (`U`; `V`; `P`,`PC`; `FN`,`IF`,`TF`,`FS`,`FT`) of one schema, by name; the schema name is parameter `@P1`
- [ ] `Columns` lists columns in `column_id` order; detail like `nvarchar(50) null`, `varchar(max) not null`, `decimal(18,2) null`, `int not null`; the object is located by `OBJECT_ID(@P1)` with `@P1` = `[db].[schema].[object]` built with `quote_ident`
- [ ] no name ever appears in the SQL text except through `quote_ident` (test with a name containing `]`, `'` and `;`)
- [ ] `children` runs the query with its parameters via `Client::query` and maps NULL detail to `""`; an error becomes its message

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

### test-coverage
# N-06 review — test-coverage, round 1

Scope: `git diff build...HEAD` (only `src/db/catalog.rs`). `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (8 catalog tests).

## Findings

- `src/db/catalog.rs:235-244` — `schemas_query_reads_the_named_database_and_only_schemas_holding_objects` does not check which type codes the `EXISTS` filters on, nor that it is correlated (`o.schema_id = s.schema_id`). Mutations that pass: drop `Function` or `Procedure` from `KINDS`; drop the correlation. Why it matters: AC "holding at least one table, view, procedure **or function**". Today a schema holding only functions or procedures could vanish from the tree, or every schema could show, and no test would fail. Fix: assert `IN ('U', 'V', 'P', 'PC', 'FN', 'IF', 'TF', 'FS', 'FT')` (order-agnostic is fine) and `o.schema_id = s.schema_id`.
- `src/db/catalog.rs:266-277` and `:282-292` — the tests never check that every catalog view is qualified with the database. The Objects test asserts `contains("[Sales]")`, which one occurrence satisfies. The Columns test does not assert the database in the SQL at all. The ODD test (`:320,329,338`) also uses only `contains`. Mutations that pass: `JOIN sys.schemas` without `{db}.` in Objects; `FROM sys.columns` / `JOIN sys.types` without `{db}.` in Columns. Why it matters: the unqualified view reads the session's database. Objects then joins the wrong `schema_id`s, and Columns gets an `OBJECT_ID` from another database and returns empty or wrong columns. The Schemas test already does this right (`matches("[Sales].sys").count() == 2`). Fix: use the same count, 2, in Objects and Columns.
- `src/db/catalog.rs:216-220` — `quote_ident_doubles_every_closing_bracket` uses inputs with at most one `]` (ODD also has one). A `replacen(']', "]]", 1)` regression passes every test, yet a second `]` would then close the identifier early and inject. Fix: add `quote_ident("a]]b") == "[a]]]]b]"` or a name like `"]x]"`.

## Handoff (not rework: the plan defers live coverage of `children` to N-09)

- `column_detail_sql_formats_length_precision_and_nullability` (`:296-311`) checks SQL fragments against the implementation. It catches a missing `/2`, `-1` or nullability check. It does not catch type-list mistakes: `nvarchar` in the byte-length list, a missing `numeric`/`varbinary`, a precedence slip. The AC strings `nvarchar(50) null`, `varchar(max) not null`, `decimal(18,2) null` and `int not null` can only be proven against a server. The N-09 live test must create such a table and assert these four detail strings exactly, in `column_id` order.
- `children`: NULL detail → `""` and error → message have no test. N-09's live test should cover both (e.g. `Columns` on a missing object returns `Ok(vec![])`; `Schemas` on a nonexistent database returns `Err` with the server message).



