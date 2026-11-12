# Review brief F-05 — facet: architecture

You review ONE facet of card F-05. You do not fix anything; you do not commit.

## The card
## Story

As an Elasticsearch user, I want shards, unassigned reasons and index settings as tables, so that a yellow cluster explains itself.

## Scope

- `diagnostics/elasticsearch/{shards,allocation-explain,indices,nodes}.es`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] shards: `GET /_cat/shards?format=json` with state; allocation explain (`GET /_cluster/allocation/explain`, a 400 "no unassigned shards" becomes a one-row message); indices with settings (shards, replicas, refresh) and stats; nodes with heap and disk
- [ ] all pass the gate; live test on 19200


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
