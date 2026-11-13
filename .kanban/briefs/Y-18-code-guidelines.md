# Review brief Y-18 — facet: code-guidelines

You review ONE facet of card Y-18. You do not fix anything; you do not commit.

## The card
## Story

As a user on a mis-mapped keyboard, I want no key chord to quit Osprey, so that I do not lose my work by accident.

## Scope

- egui quit_shortcuts emptied at startup

## Out of scope

- a confirm-on-close dialog

## Acceptance criteria

- [ ] kittest: COMMAND+Q (logical key Q) in the App sends no ViewportCommand::Close and the app keeps drawing
- [ ] test: the App's egui options have no quit shortcut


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
