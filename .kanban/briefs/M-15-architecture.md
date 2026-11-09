# Review brief M-15 — facet: architecture

You review ONE facet of card M-15. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want the live tests to reach only the server I name, so that they never send logins to whatever happens to listen on localhost:1433 (on this Mac: a tunnel to a client database).

## Scope

- `tests/live.rs`: host and port from `MSSQL_TEST_HOST` / `MSSQL_TEST_PORT`, both required alongside `MSSQL_TEST_PASSWORD`; a test without them fails with a message naming the three variables
- the file's `//!` doc names the three variables

## Out of scope

- any change under `src/`

## Acceptance criteria

- [ ] `tests/live.rs` contains no literal port or host
- [ ] `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored` is green (checked by the overseer)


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
