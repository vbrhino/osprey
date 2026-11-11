# Review brief F-04 — facet: architecture

You review ONE facet of card F-04. You do not fix anything; you do not commit.

## The card
## Story

As a Redis user, I want slow commands, clients and command stats as tables, so that I find what loads the cache.

## Scope

- `diagnostics/redis/{slowlog,clients,commandstats,config}.redis`
- `src/kv/reply.rs`: shapes for `SLOWLOG GET`, `CLIENT LIST`, `INFO commandstats`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] slow log: id, time, duration µs, command, client; `CLIENT LIST` → one row per client with its `key=value` fields as columns; `INFO commandstats` → command, calls, usec, usec per call
- [ ] the slow-log threshold (`CONFIG GET slowlog-log-slower-than`) is a second set
- [ ] runs on a read-only profile without override; live test on 16379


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
