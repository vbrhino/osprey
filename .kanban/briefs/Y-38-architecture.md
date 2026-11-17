# Review brief Y-38 — facet: architecture

You review ONE facet of card Y-38. You do not fix anything; you do not commit.

## The card
## Story

As a user on a shared production Redis, I want opening a big key to read it in pages, so that Osprey never blocks the server the way `HGETALL` on a million fields does.

## Scope

- `view_command` becomes paged: hash `HSCAN k 0 COUNT 1000`, set `SSCAN k 0 COUNT 1000`, zset `ZRANGE k 0 999 WITHSCORES` (index window), list `LRANGE k 0 999`, stream `XREVRANGE k + - COUNT 1000`
- a string: `STRLEN` first; ≤ 1 MiB → `GET`; larger → `GETRANGE k 0 1048575` and the status says `first 1 MiB of <size>`
- `Load more` under the grid continues from the cursor (SCAN types) or the next window (list, zset, stream); it appends to the same result set
- the status line says `<shown> of <total>` with the total from `HLEN`/`SCARD`/`ZCARD`/`LLEN`/`XLEN`

## Out of scope

- the key header (Y-39)
- per-type looks (Y-41)

## Acceptance criteria

- [ ] test: `view_command` for each type gives the paged command above; nothing sends `HGETALL`, `SMEMBERS` or an unbounded `GET`
- [ ] live: a hash of 2 500 fields made by the test shows 1 000-ish rows (HSCAN COUNT is a hint: assert ≥ 1 and that `Load more` until the cursor is 0 yields all 2 500 distinct fields exactly once)
- [ ] live: a 3 MiB string shows its first 1 MiB and the status names 3 MiB
- [ ] live: a list of 2 500 shows 1 000, `Load more` twice reaches 2 500 and the button disappears
- [ ] the read-only gate still classifies every command used as a read (they are on the list)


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
