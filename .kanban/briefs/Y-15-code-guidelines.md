# Review brief Y-15 — facet: code-guidelines

You review ONE facet of card Y-15. You do not fix anything; you do not commit.

## The card
## Story

As a user searching an index, I want the request in the console to be readable, so that no tofu boxes show.

## Scope

- console text escapes the highlight tags
- detection of marks still works

## Out of scope

- match column layout
- which documents match

## Acceptance criteria

- [ ] UAT `finding_paid_orders_of_one_customer_without_a_query` passes (live ES)
- [ ] test: the console text of a search contains `\\ue000` and no raw U+E000/U+E001
- [ ] live ES: the match column still shows the marked range for a keyword field (existing Y-13 test stays green)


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
