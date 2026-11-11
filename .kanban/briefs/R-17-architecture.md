# Review brief R-17 — facet: architecture

You review ONE facet of card R-17. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to see my indices and aliases and their fields, so that I know what I can query.

## Scope

- new `src/ui/index_tree.rs` (+ `pub mod index_tree;` in `src/ui/mod.rs`)

## Out of scope

- placing it in the connections tree (R-19)

## Acceptance criteria

- [ ] `request()` returns `ListIndices` once until answered or failed; `apply` takes only the awaited `EsListed { index: None }` / failure
- [ ] `show`: a filter box (substring, case-insensitive), then indices and aliases sorted by name, each with its detail in weak text; expanding a row sends `ListFields` once (pending tracked per index) and lists the fields (name + type weak); a failure shows its message and re-requests on the next expand
- [ ] a click on an index or alias name returns `Open(name)`; long lists use `ScrollArea::show_rows`
- [ ] tested with egui frames like `src/ui/key_tree.rs` tests (read them as the model)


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
