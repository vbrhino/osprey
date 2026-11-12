# Review brief F-11 — facet: code-guidelines

You review ONE facet of card F-11. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want the assistant to read my plan, so that I get a likely cause and fix in plain words.

## Scope

- a button on the plan view builds a compact summary (operators, costs, warnings, missing indexes, skew; no row data; literals masked) and sends it through the existing AI path

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a local-only profile never calls a remote provider (tested)
- [ ] the prompt is viewable before sending
- [ ] the summary stays under a fixed budget (tested); an estimated plan yields no actual-row claims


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
