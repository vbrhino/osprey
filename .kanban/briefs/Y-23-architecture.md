# Review brief Y-23 — facet: architecture

You review ONE facet of card Y-23. You do not fix anything; you do not commit.

## The card
## Story

As a user browsing a SQL Server, I want "New query" on the context menu of a database, schema, table or view, so that I can write my own query at any moment in a fresh tab that already runs on that connection and database.

## Scope

- context menu entry `New query` on database, schema, table and view rows of the SQL object tree (also under ★ Favorites, Other schemas, Hidden)
- `ExplorerAction::NewQuery { database, schema, table }`; the app opens a new tab bound to that profile, switches the connection to that database, titles and prefills the tab

## Out of scope

- a separate connection per tab
- running the query
- Redis and Elasticsearch trees (their profile row already offers `New query`)

## Acceptance criteria

- [ ] kittest: right-click on a table `dbo.orders` in database `sales` → `New query` sends `NewQuery { database: "sales", schema: Some("dbo"), table: Some("orders") }`; on a schema `dbo` → `schema: Some("dbo"), table: None`; on a database → both `None`
- [ ] app test: `NewQuery` for a table adds a NEW tab (the shown tab's text is untouched), bound to the profile, shown, titled `orders`, with text `SELECT TOP (1000) *\nFROM [dbo].[orders];\n` and the cursor at the end; for a schema titled `sales.dbo` with empty text; for a database titled `sales` with empty text
- [ ] app test: when the connection's current database is not `sales`, exactly one `Command::UseDatabase("sales")` goes to that connection; when it already is `sales`, none
- [ ] app test: a `NewQuery` on a read-only profile opens the tab as well (the run gate still refuses writes at run time)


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
