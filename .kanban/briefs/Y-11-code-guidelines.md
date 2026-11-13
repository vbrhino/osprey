# Review brief Y-11 — facet: code-guidelines

You review ONE facet of card Y-11. You do not fix anything; you do not commit.

## The card
## Story

As a user whose profiles have no stored password, I want to save a typed password from the prompt, so that each connection asks only once.

## Scope

- Save in <store> checkbox in the prompt
- write after a successful connect only
- locked vault unlocked once per session

## Out of scope

- store choice dialog
- vault format

## Acceptance criteria

- [ ] kittest: vault store, profile without stored password: type password with Save checked, connect succeeds (live SQL), close and reopen the connection: no prompt; the vault holds the password
- [ ] kittest: a failed connect with Save checked writes nothing to the store
- [ ] kittest: with Save unchecked the password is kept for the session only (reopen: no prompt; new App with the same vault: prompt)
- [ ] kittest: store 'This session only' shows no checkbox
- [ ] kittest: opening three profiles in a row after one vault unlock never shows the unlock modal again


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
