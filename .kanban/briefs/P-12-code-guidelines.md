# Review brief P-12 — facet: code-guidelines

You review ONE facet of card P-12. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to select a cell in the grid and copy it or its row, so that I can take a value out without exporting the whole set.

## Scope

- `src/ui/grid.rs`: `Selection`, new `show_grid` signature, `row_tsv`, tests
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- multi-cell ranges
- the cell viewer (P-13)

## Acceptance criteria

- [ ] clicking a cell selects it (highlighted); `show_grid` returns the selection
- [ ] with a selection and the grid hovered: Ctrl+C (Cmd+C on macOS) copies the cell text (`NULL` → empty), Ctrl+Shift+C the row as TSV
- [ ] arrow keys move the selection within bounds, scrolling it into view
- [ ] `row_tsv` uses the TSV rules of `export`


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
