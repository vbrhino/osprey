# Review brief Y-54 — facet: code-guidelines

You review ONE facet of card Y-54. You do not fix anything; you do not commit.

## The card
## Story

As a user who browses large ES results, I want closing a tab to free its rows, so that memory does not keep a set nobody shows.

## Scope

- `doc_view::Held` keeps the `Document`, the row and a cheap identity of the set (pointer + generation or the query id), not an `Arc<ResultSet>`
- the same check for `value_view`'s cache if it holds a set

## Out of scope

- the look of the pane

## Acceptance criteria

- [ ] test: after the tab with a 100 000-row set closes, the set's `Arc::strong_count` drops to zero (a `Weak` kept by the test upgrades to None)
- [ ] test: the document of a row is still read once over 10 frames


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
