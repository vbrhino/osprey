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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
