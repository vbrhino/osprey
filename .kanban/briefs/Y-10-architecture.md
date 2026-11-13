# Review brief Y-10 — facet: architecture

You review ONE facet of card Y-10. You do not fix anything; you do not commit.

## The card
## Story

As a user whose connection gets no answer, I want to be told it timed out and what to check, so that I can fix the profile.

## Scope

- timeout errors mapped to a readable message with host, port, seconds
- Redis: TLS hint with the profile's TLS flag
- same mapping for SQL and ES timeouts

## Out of scope

- changing timeouts
- auto-detecting TLS

## Acceptance criteria

- [ ] test: a Redis server that accepts TCP and never answers (local listener) gives the No answer message naming host, port and TLS off, not 'os error'
- [ ] test: Test connection and opening the connection show the same text for that server
- [ ] test: a refused login still shows the server's error text


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-10 review — architecture, round 1

Checked: `git diff build...HEAD` (src/kv/worker.rs, src/es/worker.rs). fmt/clippy/test clean (1548 pass).

Findings:
- src/db/worker.rs:38,413,472,966 — SQL timeouts untouched; still the bare "connect timeout" with no host, port, seconds — scope says "same mapping for SQL and ES timeouts"; the SQL user gets no host/port/seconds. Gap in card scope (not in the three ACs).
- src/es/worker.rs:536-543 — ES message names `base_url` and seconds but not host/port separately, and has no "Check ..." hint; it also only covers `ureq::Error::Timeout` in `send`, with no test — scope asks for host, port, seconds and "what to check"; untested new branch.
- src/kv/worker.rs:452 `connect_text` — the TLS hint hardcodes "Azure Cache for Redis needs TLS on port 6380" for every host — misleading for non-Azure servers; low severity, taste.
- src/kv/worker.rs:379-410 — `test_connect_within`/`connect_within` add duration parameters only so tests can use short budgets; two thin wrappers each. Acceptable: no trait/generic bloat, threading untouched (sync, DB thread owns the client, no new channels). No change needed.
- Files touched stay within scope (no Cargo.toml, lib.rs, mod.rs). Test/open share `connect_within`, so wording is identical by construction.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
