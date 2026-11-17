# Review brief Y-57 — facet: code-guidelines

You review ONE facet of card Y-57. You do not fix anything; you do not commit.

## The card
## Story

As a maintainer, I want one `now_ms`, so that four copies cannot drift.

## Scope

- one `pub fn now_ms() -> i64` in a shared module (e.g. `src/clock.rs`); `src/ui/app.rs`, `src/pulsar/worker.rs`, `src/store/recents.rs`, `src/store/views.rs` use it

## Out of scope

- any behaviour change

## Acceptance criteria

- [ ] `grep -rn "fn now_ms" src` finds one definition
- [ ] verify green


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
