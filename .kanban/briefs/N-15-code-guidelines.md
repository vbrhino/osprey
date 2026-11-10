# Review brief N-15 — facet: code-guidelines

You review ONE facet of card N-15. You do not fix anything; you do not commit.

## The card
## Story

As the app, I want the session to know the database queries run in, so that history and favorites use the right key.

## Scope

- `src/ui/session.rs`: `context` field, `ContextChanged`/`Disconnected` handling, tests

## Out of scope

- routing explorer events (the app does)

## Acceptance criteria

- [ ] `ContextChanged(key)` sets `context`
- [ ] `Disconnected` clears `context`; `Connected` leaves it (the worker sends `ContextChanged` right after)
- [ ] `Explored`, `ExploreFailed`, `UseFailed` change nothing in the session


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
