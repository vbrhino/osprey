# Review brief Q-20 — facet: architecture

You review ONE facet of card Q-20. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Redis replies shown as tables, so that a hash reads as fields and values and a sorted set as members and scores.

## Scope

- new `src/kv/reply.rs`, `src/kv/mod.rs`

## Out of scope

- the worker (Q-21)

## Acceptance criteria

- [ ] scalars (bulk string, simple string, int, double, bool, verbatim) → one column `value`, one row; nil → one NULL cell; an error reply is not shaped (the worker reports it)
- [ ] `HGETALL` / `CONFIG GET` (flat array or map) → columns `field`,`value`; any command with a `WITHSCORES` argument → `member`,`score`; `XRANGE`/`XREVRANGE` → `id`,`field`,`value`, one row per field
- [ ] other arrays and sets → `#`,`value` (1-based); nested arrays inside a value become one line of text `[a, b]`
- [ ] binary data that is not UTF-8 is shown as `\xHH` escapes, never panics
- [ ] `view_command`: string GET, hash HGETALL, list `LRANGE k 0 999`, set SMEMBERS, zset `ZRANGE k 0 999 WITHSCORES`, stream `XRANGE k - + COUNT 1000`, other → `TYPE k`; the key goes through `quote_arg`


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
