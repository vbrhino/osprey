# Review brief M-10 — facet: code-guidelines

You review ONE facet of card M-10. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to press Cmd/Ctrl+Enter to run the selected SQL or the whole buffer, so that I can run one statement out of a larger script.

## Scope

- `src/ui/editor.rs`: `sql_to_run`, `Editor`, tests for `sql_to_run`

## Out of scope

- syntax highlighting
- autocomplete
- multiple tabs

## Acceptance criteria

- [ ] no selection or an empty selection → the whole text, trimmed
- [ ] a selection → that text, trimmed; ranges are char indices, so a selection after multi-byte chars (`é`, `€`) returns the right slice
- [ ] a reversed range (start > end) is treated as the same selection
- [ ] a range past the end is clamped to the text
- [ ] Cmd/Ctrl+Enter makes `show` return `Some(sql)` and does not insert a newline; whitespace-only SQL returns `None` (checked by the overseer)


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
