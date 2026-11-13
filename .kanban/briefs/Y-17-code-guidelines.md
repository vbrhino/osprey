# Review brief Y-17 — facet: code-guidelines

You review ONE facet of card Y-17. You do not fix anything; you do not commit.

## The card
## Story

As a user adding a Redis or ES connection, I want a clearly labelled TLS option with a sensible default, so that a plain server connects.

## Scope

- labels per kind
- defaults per kind for new profiles
- trust-cert only with TLS

## Out of scope

- TLS negotiation

## Acceptance criteria

- [ ] kittest: a new Redis profile shows `TLS` unchecked and no trust-cert box
- [ ] kittest: a new ES profile with host `https://x.example.test` has TLS checked, with `http://` unchecked
- [ ] kittest: a new SQL profile shows `Encrypt connection (TLS)` checked
- [ ] kittest: editing a saved Redis profile with encrypt=true keeps it checked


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
