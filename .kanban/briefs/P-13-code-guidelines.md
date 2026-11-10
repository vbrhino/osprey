# Review brief P-13 — facet: code-guidelines

You review ONE facet of card P-13. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to read a long, JSON or XML value in full and pretty-printed, so that NVARCHAR(MAX) and XML columns are usable.

## Scope

- `src/ui/cell_view.rs`: `Pretty`, `prettify`, `show_cell`, tests

## Out of scope

- editing values

## Acceptance criteria

- [ ] a JSON object or array (after trimming) prettifies with 2-space indent; invalid JSON falls back to `Text`
- [ ] XML starting with `<` prettifies with 2-space indent per element depth, text and attributes kept, via `roxmltree`; invalid XML falls back to `Text`
- [ ] plain text returns unchanged as `Text`
- [ ] `show_cell`: column name, `JSON`/`XML`/`Text` label, a read-only scrollable monospace view, a `Copy` button; NULL shows `NULL` in weak text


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
