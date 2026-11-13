# Review brief Y-09 — facet: code-guidelines

You review ONE facet of card Y-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the app not to die on Ctrl+A, and a crash to leave a log, so that problems can be fixed.

## Scope

- panic hook writing crash.log in the data dir
- Ctrl+A in every focus state reproduced under kittest
- cause of any panic fixed

## Out of scope

- keyboard-layout remapping
- a quit shortcut

## Acceptance criteria

- [ ] test: a panic on a thread appends message, location and backtrace to crash.log in the data dir (temp dir in the test)
- [ ] kittest: Ctrl+A in each focus state listed in the brief leaves the app running
- [ ] report names the panic found and its cause, or states that none reproduced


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
