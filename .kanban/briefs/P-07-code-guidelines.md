# Review brief P-07 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-07 review — code-guidelines — round 1

Scope: `git diff build...HEAD` (only `src/db/catalog.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all green (250 passed). No `#[allow(..)]` added.

## Findings

- `src/db/catalog.rs:299` + `:327` — **defect** — `sys.objects.type` is `char(2)`, so the server sends `'U '`, `'V '`, `'P '` space-padded; `text(row, 2)` keeps the padding and `kind_for_code("U ")` finds nothing, so `catalog` fails with `unknown object type: U ` on any database holding a table, view or plain procedure. (`definition_query` is unaffected: `o.type = 'U'` / `IN (…)` compare with trailing-space semantics in SQL.) No test catches it: the unit tests check SQL text only and `tests/live.rs` has no catalog/definition case. Fix: `RTRIM(o.type)` in `catalog_query`, or trim in Rust — and add a live test for `catalog` and `definition`.
- `src/db/catalog.rs:297-299` — needless allocation per row — `schema`, `name` and `code` are each turned into an owned `String` for every (object, column) row; `code` is only looked up and dropped, and `schema`/`name` are dropped on every row that continues the previous object. The catalog of a large database is tens of thousands of rows. Borrow with `row.try_get::<&str, _>` and call `to_owned()` only when pushing a new `CatalogObject`; the borrowed code also takes the `.trim()` from the finding above.
- `src/db/catalog.rs:280-283` — `text` maps SQL NULL to `""`, so `OBJECT_DEFINITION` returning NULL (encrypted module, CLR `PC`/`FS`/`FT`, no `VIEW DEFINITION` permission) makes `definition` return `Ok("")` instead of an error; the caller cannot tell "no source" from "empty source". Use `text_opt` and fail with a message (e.g. `no definition: [s].[o]`).
- `src/db/catalog.rs:258`, `:278`, `:293` — `let rows = rows(client, …)` shadows the helper fn `rows` with a local of the same name; compiles, but reads ambiguously. Name the helper `first_result` (or similar).

## Verdict

The first finding makes `catalog` unusable against a real server; that and the per-row allocations sit on the same three lines and are fixed together.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
