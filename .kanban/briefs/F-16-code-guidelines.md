# Review brief F-16 — facet: code-guidelines

You review ONE facet of card F-16. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want `sel<Tab>` to expand to a template, so that common queries are two keystrokes.

## Scope

- abbreviation + Tab expands with tab stops; per-engine list; editable in settings; shown in completion

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] `sel<Tab>` inserts the template with the cursor on the first stop (tested)
- [ ] a user snippet survives restart
- [ ] no expansion inside a string or comment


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
