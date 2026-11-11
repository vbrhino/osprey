# Review brief S-08 — facet: architecture

You review ONE facet of card S-08. You do not fix anything; you do not commit.

## The card
## Story

As a user of Elasticsearch, I want cluster status, disk and heap at a glance, so that I notice a yellow cluster or a filling disk.

## Scope

- new `src/es/health.rs`; `EsCommand::Health`; handling in `src/es/worker.rs`; `tests/live_es.rs`

## Out of scope

- UI wiring (S-10)

## Acceptance criteria

- [ ] `EsCommand::Health` sends the three GETs of the architecture and `Event::Health`; one failing call becomes an `n/a` item
- [ ] pure `assess(health, allocation, nodes_stats: &serde_json::Value) -> Health` applies the levels (table tests: yellow → warn, red → bad, disk 87 % → warn, 92 % → bad, heap 80 % → warn)
- [ ] live test on 19200 returns status, disk and heap items (a single-node cluster with replicas may be yellow: assert the item exists, not its level)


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
