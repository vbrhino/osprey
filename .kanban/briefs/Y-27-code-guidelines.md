# Review brief Y-27 — facet: code-guidelines

You review ONE facet of card Y-27. You do not fix anything; you do not commit.

## The card
## Story

As a user who works in the same handful of tables every day, I want a `Recent` branch per database with the tables I opened last, so that I reach them in one click.

## Scope

- store migration 9 `recent_objects`; `Store::recent_objects` / `Store::touch_object`
- a table or view opened (rows, New query, Script as, palette Enter) is touched
- branch `Recent` above `★ Favorites` in each database: the 10 most recent, with their age (`today`, `yesterday`, `3 d`)

## Out of scope

- recents for procedures/functions
- syncing across machines
- clearing recents (a later card if asked)

## Acceptance criteria

- [ ] store test: touching `dbo.Contract` twice keeps one row with count 2 and the later time; the list is newest first, capped at the limit asked; another server sees none
- [ ] store test: migration 9 on a v8 file keeps its rows; `user_version` 9
- [ ] app test: opening a table tab, a New query on a table and a palette Enter on a table each touch it once
- [ ] kittest: `Recent` shows above `★ Favorites` with the newest first and its age; clicking one opens its rows like a tree click; no `Recent` row when the list is empty
- [ ] a store write that fails does not stop the table from opening (said where favourites say theirs)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
