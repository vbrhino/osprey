# Review brief R-24 — facet: architecture

You review ONE facet of card R-24. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want `GET /_all/_search` and `GET /_all/_mapping` to work on a read-only connection, so that searching every index is possible.

## Scope

- `src/es/readonly.rs`

## Out of scope

- any other endpoint

## Acceptance criteria

- [ ] a leading `_all` segment counts as an index name: `GET /_all/_search`, `POST /_all/_count`, `GET /_all/_mapping` pass; `POST /_all/_bulk`, `POST /_all/_update_by_query` and `DELETE /_all` stay refused (table tests)
- [ ] `GET /_all` (index info) passes; `POST /_all` refused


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
