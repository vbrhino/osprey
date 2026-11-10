# Review brief N-03 — facet: architecture

You review ONE facet of card N-03. You do not fix anything; you do not commit.

## The card
## Story

As a user with client credentials, I want a connection to carry its read-only flag and never print its password, so that the gate knows what to enforce and no panic or log leaks a secret.

## Scope

- `src/conn/config.rs`: `read_only` field, hand-written `Debug`, `DbKey`, tests
- every struct literal of `ConnConfig` elsewhere gains `read_only: false` (compile fix only)

## Out of scope

- using `read_only` anywhere (N-08 does)
- `to_tiberius` and `display_name` behaviour

## Acceptance criteria

- [ ] `format!("{:?}", cfg)` never contains the password; a non-empty password prints as `"***"`, an empty one as `""`
- [ ] `Debug` still shows every other field, including `read_only`
- [ ] `DbKey` exists exactly as in `architecture.md`
- [ ] `to_tiberius` and `display_name` are unchanged (existing tests stay green)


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
