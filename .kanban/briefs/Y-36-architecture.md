# Review brief Y-36 — facet: architecture

You review ONE facet of card Y-36. You do not fix anything; you do not commit.

## The card
## Story

As a CE developer, I want a topic to open as one page with its partitions, rates and storage on top and its subscriptions with backlog and consumers, so that I see at a glance whether a consumer keeps up.

## Scope

- `Open` on a topic (tree click) opens a topic tab: the Y-37 strip with the request, a header (topic name, `N partitions`, rate in/out, storage, schema type) and sub-tabs `Overview` · `Messages` · `Schema`
- Overview: subscriptions table `subscription | type | consumers | backlog | rate out` with a backlog bar relative to the largest backlog; a subscription with backlog > 0 and 0 consumers is a warning
- one `stats` GET (partitioned: `partitioned-stats`) on open and on `Refresh`; the status shows the time of the stats
- the tree's `Stats` menu item opens this tab on Overview

## Out of scope

- Messages tab (Y-35)
- Schema tab and decoding (Y-47)
- auto refresh (PX1 not chosen)

## Acceptance criteria

- [ ] live: a local topic with subscriptions `s1` (1 consumer-less, backlog 5 after the test publishes 5) shows `s1 · Exclusive/Shared · 0 · 5` with a warning
- [ ] live: a 3-partition topic shows `3 partitions` and sums rates across partitions
- [ ] test: open sends exactly one stats GET, without query parameters; Refresh one more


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
