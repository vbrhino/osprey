# Review brief Y-43 — facet: architecture

You review ONE facet of card Y-43. You do not fix anything; you do not commit.

## The card
## Story

As a user with a family of hashes (`shop:customer:*`), I want to open the folder as one table with a row per key and the fields as columns, so that I compare customers without opening fifty tabs.

## Scope

- folder context menu `Open as table` (only when the folder's loaded keys are all hashes)
- a tab: one row per key (max 200, in key order), column `key` + the union of field names; each key read with `HSCAN k 0 COUNT 100` once, pipelined in batches of 50
- keys above 200: the status says `200 of N keys`; a hash with more than 100 fields shows the first 100 and a `…` cell
- click a row's key: opens that key's own tab

## Out of scope

- sets/zsets as tables
- server-side sort or filter

## Acceptance criteria

- [ ] live: `Open as table` on `shop:customer` shows 50 rows with columns `key name city`, `Klant 1`/`Antwerpen` on `shop:customer:1`
- [ ] test: a folder with a string key in it offers no `Open as table`
- [ ] test: 450 hash keys send 200 `HSCAN`s in 4 pipelines and nothing more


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
