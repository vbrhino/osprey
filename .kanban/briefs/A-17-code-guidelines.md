# Review brief A-17 — facet: code-guidelines

You review ONE facet of card A-17. You do not fix anything; you do not commit.

## The card
## Story

As a user confirming a write, I want to see every write in the script, so that I confirm what really runs.

## Scope

- the confirm dialog shows the full script scrollable, or a list of every refused statement with line numbers, plus batch and statement counts

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: a script with writes on lines 3 and 40 lists both
- [ ] the counts are shown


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
