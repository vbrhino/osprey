# Review brief P-08 — facet: architecture

You review ONE facet of card P-08. You do not fix anything; you do not commit.

## The card
## Story

As the editor and explorer, I want the DB thread to answer definition and catalog requests, so that scripting, go-to-definition, completion and quick search have their data.

## Scope

- `src/db/worker.rs`: the two arms
- `tests/live.rs`: live tests

## Out of scope

- caching (the app)

## Acceptance criteria

- [ ] `Definition` → `Definition { request_id, text }` or `DefinitionFailed`; not connected → `DefinitionFailed("not connected")`
- [ ] `LoadCatalog { database }` → `Catalog { database, objects }`; an error sends nothing but is not silent: it becomes `UseFailed { database, message }` (shown in the status line)
- [ ] live: on `mssql_ui_live` (created as in N-09) the definition of `dbo.t` contains `CREATE TABLE [dbo].[t]` and `[id] INT NOT NULL`; a view `dbo.v` (created by the test) returns its `CREATE VIEW` text; the catalog contains `dbo.t` with columns `id`, `name` in order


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
