# Review brief A-03 — facet: architecture

You review ONE facet of card A-03. You do not fix anything; you do not commit.

## The card
## Story

As a user whose VPN dropped or whose server restarted, I want the next run to reconnect by itself, so that I do not disconnect and connect by hand.

## Scope

- SQL and Redis workers: an IO/protocol error marks the connection dead; the next command reconnects once with the same config and restores `USE <db>` / `SELECT <n>`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live with a killable local proxy: after the proxy dies and comes back, the next SQL run succeeds and the status said `reconnecting`
- [ ] same for Redis
- [ ] a reconnect that fails emits `Disconnected` with the reason; the tree reloads after a reconnect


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
