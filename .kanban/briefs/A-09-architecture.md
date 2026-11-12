# Review brief A-09 — facet: architecture

You review ONE facet of card A-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want secrets masked and my history bounded, so that the tool never shows or keeps more than it must.

## Scope

- Redis `CONFIG GET` masks values of `requirepass`, `masterauth`, `*password*` as `***`
- per AI provider: include server name and last error text yes/no (default no for non-local)
- history retention setting (days, default 90) pruning on start

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `CONFIG GET requirepass` on a read-only profile shows `***`
- [ ] test: a non-local provider prompt carries no server name or error text by default
- [ ] test: entries older than the retention are pruned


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
