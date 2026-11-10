# Review brief P-22 — facet: code-guidelines

You review ONE facet of card P-22. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want my editor tabs back after a restart, so that work in progress survives closing the app.

## Scope

- `src/store/tabs.rs`: `SavedTab`, `tabs`, `save_tabs`, tests

## Out of scope

- tabs UI (P-23)

## Acceptance criteria

- [ ] `save_tabs` replaces all rows in one transaction, positions 0..n
- [ ] `tabs()` returns them by position
- [ ] saving an empty list clears them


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
