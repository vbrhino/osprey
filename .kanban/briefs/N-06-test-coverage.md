# Review brief N-06 — facet: test-coverage

You review ONE facet of card N-06. You do not fix anything; you do not commit.

## The card
## Story

As the explorer, I want one query per tree level (databases, schemas, objects, columns) with names passed as parameters, so that the tree loads lazily and an odd database or schema name can never break or inject into the query.

## Scope

- `src/db/catalog.rs`: `ObjectKind`, `Node`, `Item`, `quote_ident`, `children_query`, `children`, tests

## Out of scope

- sending or caching (protocol / worker / UI cards)
- indexes, triggers, keys (later)

## Acceptance criteria

- [ ] `quote_ident("a]b")` is `[a]]b]`
- [ ] `Databases` lists `sys.databases` the login can access (`HAS_DBACCESS(name) = 1`), detail = `state_desc`, by name
- [ ] `Schemas { database }` lists schemas of that database holding at least one table, view, procedure or function, by name; the database name appears only via `quote_ident`
- [ ] `Objects` lists one kind (`U`; `V`; `P`,`PC`; `FN`,`IF`,`TF`,`FS`,`FT`) of one schema, by name; the schema name is parameter `@P1`
- [ ] `Columns` lists columns in `column_id` order; detail like `nvarchar(50) null`, `varchar(max) not null`, `decimal(18,2) null`, `int not null`; the object is located by `OBJECT_ID(@P1)` with `@P1` = `[db].[schema].[object]` built with `quote_ident`
- [ ] no name ever appears in the SQL text except through `quote_ident` (test with a name containing `]`, `'` and `;`)
- [ ] `children` runs the query with its parameters via `Client::query` and maps NULL detail to `""`; an error becomes its message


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

# N-06 review — test-coverage, round 1

Scope: `git diff build...HEAD` (only `src/db/catalog.rs`). `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (8 catalog tests).

## Findings

- `src/db/catalog.rs:235-244` — `schemas_query_reads_the_named_database_and_only_schemas_holding_objects` does not check which type codes the `EXISTS` filters on, nor that it is correlated (`o.schema_id = s.schema_id`). Mutations that pass: drop `Function` or `Procedure` from `KINDS`; drop the correlation. Why it matters: AC "holding at least one table, view, procedure **or function**". Today a schema holding only functions or procedures could vanish from the tree, or every schema could show, and no test would fail. Fix: assert `IN ('U', 'V', 'P', 'PC', 'FN', 'IF', 'TF', 'FS', 'FT')` (order-agnostic is fine) and `o.schema_id = s.schema_id`.
- `src/db/catalog.rs:266-277` and `:282-292` — the tests never check that every catalog view is qualified with the database. The Objects test asserts `contains("[Sales]")`, which one occurrence satisfies. The Columns test does not assert the database in the SQL at all. The ODD test (`:320,329,338`) also uses only `contains`. Mutations that pass: `JOIN sys.schemas` without `{db}.` in Objects; `FROM sys.columns` / `JOIN sys.types` without `{db}.` in Columns. Why it matters: the unqualified view reads the session's database. Objects then joins the wrong `schema_id`s, and Columns gets an `OBJECT_ID` from another database and returns empty or wrong columns. The Schemas test already does this right (`matches("[Sales].sys").count() == 2`). Fix: use the same count, 2, in Objects and Columns.
- `src/db/catalog.rs:216-220` — `quote_ident_doubles_every_closing_bracket` uses inputs with at most one `]` (ODD also has one). A `replacen(']', "]]", 1)` regression passes every test, yet a second `]` would then close the identifier early and inject. Fix: add `quote_ident("a]]b") == "[a]]]]b]"` or a name like `"]x]"`.

## Handoff (not rework: the plan defers live coverage of `children` to N-09)

- `column_detail_sql_formats_length_precision_and_nullability` (`:296-311`) checks SQL fragments against the implementation. It catches a missing `/2`, `-1` or nullability check. It does not catch type-list mistakes: `nvarchar` in the byte-length list, a missing `numeric`/`varbinary`, a precedence slip. The AC strings `nvarchar(50) null`, `varchar(max) not null`, `decimal(18,2) null` and `int not null` can only be proven against a server. The N-09 live test must create such a table and assert these four detail strings exactly, in `column_id` order.
- `children`: NULL detail → `""` and error → message have no test. N-09's live test should cover both (e.g. `Columns` on a missing object returns `Ok(vec![])`; `Schemas` on a nonexistent database returns `Err` with the server message).

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
