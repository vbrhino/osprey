# Review brief Y-10 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
