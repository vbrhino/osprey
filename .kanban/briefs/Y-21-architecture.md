# Review brief Y-21 — facet: architecture

You review ONE facet of card Y-21. You do not fix anything; you do not commit.

## The card
## Story

As a user of databases with many schemas I do not care about, I want to hide schemas and star the ones I use, so that the tree shows what I work in first and the rest only on demand.

## Scope

- store migration 8 `schema_marks` + `Store::schema_marks` / `Store::set_schema_mark`
- `Link::schema_marks`, `TreeCtx::schema_marks`, `ExplorerAction::SetSchemaMark`
- schema context menu: Favorite schema / Remove favorite, Hide schema / Unhide schema
- database body order: ★ Favorites, favourite schemas, `Other schemas (n)` (only when a favourite schema exists), `Hidden (n)`

## Out of scope

- filtering in the catalog SQL
- profile export/import of marks
- Redis/ES trees
- hiding whole databases

## Acceptance criteria

- [ ] store test: marks round-trip per (server_name, database, schema); setting `None` removes the row; a second mark replaces the first; another server_name sees none
- [ ] store test: migration 8 on a v7 file keeps its rows and `user_version` becomes 8
- [ ] kittest: `Hide schema` on a schema sends `SetSchemaMark { mark: Some(Hidden) }`; the app writes it and the schema moves under a collapsed `Hidden (1)` branch at the bottom of its database, without a new catalog request
- [ ] kittest: under `Hidden (n)` a schema's menu offers `Unhide schema`, which sends `mark: None` and the schema is back in the list
- [ ] kittest: with one favourite schema, it is listed first with the star, and every other visible schema is under a collapsed `Other schemas (n)` branch; with no favourite schema there is no such branch
- [ ] kittest: a starred table in a hidden schema still shows under ★ Favorites
- [ ] a store write that fails leaves the tree as it was and shows the error where favourites show theirs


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
