# Review brief R-19 — facet: architecture

You review ONE facet of card R-19. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to browse an open Elasticsearch connection in the tree and open an index with one click, so that it works like the SQL and Redis connections.

## Scope

- `src/ui/link.rs`: `Link.indices: IndexTree`
- `src/ui/conn_tree.rs`: index tree under an open ES profile
- `src/ui/tabs.rs`: `Tab.index`, `Tabs::open_index`
- `src/ui/app/**`: routing

## Out of scope

- filtering/sorting index tabs on the server

## Acceptance criteria

- [ ] an open ES profile shows its `IndexTree` in the connections tree; its `Send(cmd)` goes to that link's ES thread; `EsListed`/`EsListFailed` reach that link's tree; the tree resets on a new connection
- [ ] `Open(index)` → `tabs.open_index(profile_id, index)` (reuse per profile, title = index, script `GET /<index>/_search` + body `{"size": 1000, "query": {"match_all": {}}`) and runs it
- [ ] `TreeAction` gains what it needs following the existing `OpenKey` pattern (tested on the action handler)
- [ ] the table of hits sorts locally on header click like any free query tab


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
