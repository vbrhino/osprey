# Review brief Q-12 — facet: code-guidelines

You review ONE facet of card Q-12. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a click on a table or view name to open its rows, and the arrow to show its columns, so that the most common action is one click.

## Scope

- `src/ui/explorer.rs`: `ExplorerAction::OpenTable`, table/view rows
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- what the app does with it (Q-24)

## Acceptance criteria

- [ ] a table or view row is an arrow (toggles the columns, lazy-loaded as now) plus a clickable name; a click on the name returns `OpenTable { database, schema, name }` and does not toggle
- [ ] the context menu keeps Select top 1000, Copy name, Favorite, Script definition
- [ ] an explorer test drives a click on a table name and finds exactly one `OpenTable` with the right parts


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
