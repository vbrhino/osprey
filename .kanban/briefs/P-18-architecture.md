# Review brief P-18 — facet: architecture

You review ONE facet of card P-18. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want completion, quick search, go-to-definition and Script definition to use the current database's catalog, and the explorer to toggle confirm-writes, so that these features work together.

## Scope

- `src/ui/app.rs`: catalog cache, actions, tests
- `src/ui/explorer.rs`: context menu entries `Script definition` (objects) and `Confirm writes` (databases)

## Out of scope

- tabs (P-24): a definition opens in the editor for now

## Acceptance criteria

- [ ] on `ContextChanged`: `LoadCatalog` for the database unless cached for that `DbKey`; `Catalog` events fill the cache; the editor and palette get the current database's objects
- [ ] Ctrl+P opens the palette; `SelectTop` → editor text `select_top_sql` and run; `Definition` → `Command::Definition`; `InsertName` → inserted at the editor cursor
- [ ] `GoToDefinition` resolves the identifier in the catalog (schema optional; `dbo` first) and sends `Definition`; unknown → status `not found: <name>`
- [ ] a `Definition` answer replaces the editor text (P-24 moves it to a new tab); `DefinitionFailed` → status in red
- [ ] explorer: `Script definition` on objects → `ExplorerAction::ScriptDefinition` → `Definition`; `Confirm writes` (checked when on) on databases → `SetConfirmWrites { database, on }` → stored for that database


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
