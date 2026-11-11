# Review brief Q-14 — facet: architecture

You review ONE facet of card Q-14. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want every query tab to belong to one connection and to run alongside tabs of other connections, so that I can work on two servers at once.

## Scope

- `src/ui/tabs.rs`: `Tab.profile_id`, `Tab.key`, `add_for`, `open_key`, `open_table(profile_id, ..)`, `start/running/finish/disconnected` per profile
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- the app routing (Q-15)

## Acceptance criteria

- [ ] `add_for(Some(p))` adds an active tab bound to `p`; `saved()`/`new(saved)` round-trip `profile_id`
- [ ] two profiles can each have a running tab at once; `running(p, q)` finds only the tab of that pair; `finish(p)` ends only that profile's run
- [ ] `start(p, q)` on a tab bound to another profile is refused (returns false; tested) — signature `pub fn start(&mut self, profile_id: i64, query_id: u64) -> bool`
- [ ] `open_table(p, ..)` and `open_key(p, key)` reuse only a tab of the same profile (same table on two profiles = two tabs)
- [ ] `disconnected(p)` ends p's running tab with status Failed("disconnected") and keeps results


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
