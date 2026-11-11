# Review brief A-01 — facet: code-guidelines

You review ONE facet of card A-01. You do not fix anything; you do not commit.

## The card
## Story

As a user of a hosted Redis over TLS, I want to connect, and when a connection thread dies, I want to be told, so that a link never hangs on connecting.

## Scope

- one rustls `CryptoProvider` installed at start (before any thread)
- a closed event channel of a link becomes "connection thread stopped" on that link and its tabs

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a `rediss://` connect (TLS profile against a TLS-less server is fine: it must end in `ConnectFailed`) never panics the thread (test)
- [ ] a link whose worker thread ended shows `connection thread stopped` and its running tab fails (test with a dropped fake handle)
- [ ] SQL TLS and ES https keep working (live suites green)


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
