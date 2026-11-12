# Review brief U-03 — facet: code-guidelines

You review ONE facet of card U-03. You do not fix anything; you do not commit.

## The card
## Story

As a user who needs room for results, I want to fold away the connections panel and the History/AI panel and bring them back with one click, so that the editor and grid get the full width.

## Scope

- a collapse button on each side panel; a collapsed panel leaves a slim strip with an expand button (icon + accessible name `Show connections` / `Show history and AI`) that stays visible
- shortcuts: Cmd/Ctrl+B toggles connections, Cmd/Ctrl+Alt+B toggles History/AI; state kept across restarts

## Out of scope

- other panels

## Acceptance criteria

- [ ] kittest: `Hide connections` collapses the left panel, `Show connections` brings it back at its old width; same for the right panel
- [ ] the expand strip is visible and clickable while collapsed (UAT screenshot)
- [ ] the shortcuts toggle (test); the state survives a restart (store test)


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
