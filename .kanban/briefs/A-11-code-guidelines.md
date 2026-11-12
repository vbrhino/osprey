# Review brief A-11 — facet: code-guidelines

You review ONE facet of card A-11. You do not fix anything; you do not commit.

## The card
## Story

As a user who typed `SET ROWCOUNT 2`, I want the object tree and completion to stay complete, so that a session setting does not hide databases.

## Scope

- metadata queries (explorer, catalog, completion, health) reset `ROWCOUNT 0`, `SHOWPLAN_* OFF`, `TEXTSIZE -1` first, or run on a second connection
- a non-default ROWCOUNT or SHOWPLAN shows a chip in the status bar

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: after `SET ROWCOUNT 2` the explorer lists every database
- [ ] live: after `SET SHOWPLAN_XML ON` the explorer still lists, and the chip shows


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
