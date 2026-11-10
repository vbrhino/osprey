# Review brief P-07 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-07 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/catalog.rs`. No `Cargo.toml`, `mod.rs`, `lib.rs` or other module changes. Public items (`CatalogObject`, `definition_query`, `catalog_query`, `definition`, `catalog`) match the signatures in `.kanban/architecture.md:298-305` exactly. No new traits or generics; the private `rows` helper is a shared extraction used by `children`, `definition` and `catalog`, not over-engineering. No threading surface touched (async fns on the DB thread's client; no channels, no shared state). `cargo fmt --check`, `clippy -D warnings` and `cargo test` (250 passed) are green.

## Findings

- `src/db/catalog.rs:240` + `:328` — `catalog_query` selects `o.type` raw; `sys.objects.type` is `char(2)`, so the server sends `"U "`, `"V "`, `"P "` (space-padded). `kind_for_code` compares against `"U"`, `"V"`, `"P"` and returns `None`, so `catalog` fails with `unknown object type: U ` on any database holding a table, view or plain procedure — i.e. every real database. The architecture contract of `catalog` ("every table, view, procedure and function … with columns") is never met; P-08 and the completion/quick-search consumers get an error instead of a catalog. Fix: `RTRIM(o.type)` in the query (or `.trim()` before `kind_for_code`), plus a unit test that feeds a padded code to `kind_for_code`. No SQL-text test can catch this; that is why it slipped.
- `src/db/catalog.rs:205` — `OBJECT_DEFINITION(OBJECT_ID(@P1))` with a three-part name: `OBJECT_ID` resolves in `[db]`, but `OBJECT_DEFINITION(id)` reads the *session's current* database. When the explorer scripts a view/procedure in a database other than the connection's current one, it returns NULL (→ empty string, since `text` maps NULL to `""`) or the source of an unrelated object sharing that id. The AC literally prescribes this expression, so this is a card-spec gap rather than an implementer error; `{db}.sys.sql_modules.definition` joined on `o.object_id` would be correct and stays within one file. Flag for the overseer; not counted toward the verdict.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
