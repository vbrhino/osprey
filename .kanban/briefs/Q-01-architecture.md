# Review brief Q-01 — facet: architecture

You review ONE facet of card Q-01. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want the Redis client pinned, so that the Redis cards build on it.

## Scope

- `Cargo.toml`: one line

## Out of scope

- any code

## Acceptance criteria

- [ ] `[dependencies]` gains exactly the line of the brief; `cargo build`, clippy, fmt and `cargo test -q` are green
- [ ] `cargo tree -d -e normal` shows no second `rustls` major version brought in by redis (paste its rustls lines in the report)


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
