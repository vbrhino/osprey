# Review brief A-19 — facet: code-guidelines

You review ONE facet of card A-19. You do not fix anything; you do not commit.

## The card
## Story

As a user exporting to Excel or SQL, I want NULLs, encodings and types right, so that exports open correctly.

## Scope

- CSV: NULL token option and UTF-8 BOM option; optional `'` prefix for cells starting `= + - @`; INSERT and JSON typed by `type_name` (numbers unquoted, binary as `0x…`)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] tests per option
- [ ] existing export tests pass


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
