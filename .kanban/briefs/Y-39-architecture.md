# Review brief Y-39 — facet: architecture

You review ONE facet of card Y-39. You do not fix anything; you do not commit.

## The card
## Story

As a user opening a Redis key, I want its type, length, TTL, memory and encoding above the value, so that I see at a glance how big and how long-lived it is.

## Scope

- a header row under the strip: key glyph + key name, then pills: type (glyph in its tone), length (`2 fields`, `3 items`, `118 B`), TTL (`no TTL` or a live countdown `expires in 4m 12s` computed from `PTTL` and the open time, no polling), `MEMORY USAGE` (human bytes), `OBJECT ENCODING` (weak)
- the four reads go in one pipeline when the key opens and on Refresh
- a read the login may not run (`NOPERM`) shows its pill as `n/a` and does not fail the others

## Out of scope

- per-type body (Y-41)

## Acceptance criteria

- [ ] live: `shop:customer:1` shows `hash`, `2 fields`, `no TTL`, a byte size and `listpack`
- [ ] live: a key the test sets with `PX 60000` shows `expires in` with a value between 50 s and 60 s
- [ ] test: a `NOPERM` reply to `MEMORY USAGE` gives `n/a` for that pill only
- [ ] test: the header asks once per open/refresh, never per frame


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
