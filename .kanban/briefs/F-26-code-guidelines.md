# Review brief F-26 — facet: code-guidelines

You review ONE facet of card F-26. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to run the same check on TST, ACC and PRD at once, so that comparing environments is one action.

## Scope

- `Run on…` → tick profiles → one result tab per connection with its colour pill; optional merged grid with a `connection` column

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] each connection's own gate and confirm rules apply; a refused write on one does not stop the others (tested with fakes)
- [ ] one failure shows only in its tab; cancel stops all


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
