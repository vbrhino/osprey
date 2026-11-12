# Review brief A-21 — facet: code-guidelines

You review ONE facet of card A-21. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Cancel to stop anything that waits on the server, so that a half-open connection never hangs the app.

## Scope

- every await on the SQL client goes through the cancellable wait; tree and catalog requests can be cancelled

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live with a half-open proxy: Cancel returns within 1 s
- [ ] a tree request can be cancelled (test)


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
