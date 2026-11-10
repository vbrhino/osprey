# Review brief N-06 — facet: architecture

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
