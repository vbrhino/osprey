# Review brief N-07 — facet: architecture

You review ONE facet of card N-07. You do not fix anything; you do not commit.

## The card
## Story

As the UI, I want commands to explore the catalog and switch database, and events that report the current database, so that the explorer and the history can follow the server.

## Scope

- `src/db/protocol.rs`: new `Command` and `Event` variants
- `src/db/worker.rs` and `src/ui/session.rs`: only the match arms needed to compile (worker: `Explore`/`UseDatabase` answer `ExploreFailed`/`UseFailed` with message `"not implemented"`; session: new events change nothing)

## Out of scope

- worker behaviour (N-08, N-09)
- session behaviour (N-15)

## Acceptance criteria

- [ ] `Command` and `Event` match `architecture.md` exactly
- [ ] `cargo test -q` stays green with the placeholder arms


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
