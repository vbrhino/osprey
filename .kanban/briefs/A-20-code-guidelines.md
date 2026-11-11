# Review brief A-20 — facet: code-guidelines

You review ONE facet of card A-20. You do not fix anything; you do not commit.

## The card
## Story

As a Mac user, I want Cmd+Enter, Cmd+P, Cmd+T, Cmd+W, so that the app feels native.

## Scope

- `Modifiers::COMMAND` instead of `CTRL` for app shortcuts; Cmd/Ctrl+W closes a tab; `GO <n>` repeats the batch or is refused with a clear message; completion also opens on Alt+Space (Ctrl+Space is the macOS input-source switch)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] kittest: Cmd+Enter runs, Cmd+W closes a tab (with COMMAND modifiers)
- [ ] test: `GO 3` runs the batch three times or gives the message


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
