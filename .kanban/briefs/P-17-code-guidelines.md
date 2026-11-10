# Review brief P-17 — facet: code-guidelines

You review ONE facet of card P-17. You do not fix anything; you do not commit.

## The card
## Story

As a user in a large database, I want to type a few letters and jump to a table, view or procedure, so that I never scroll a tree of hundreds of objects.

## Scope

- `src/ui/palette.rs`: `Palette`, `PaletteAction`, `rank`, tests

## Out of scope

- wiring (P-18)

## Acceptance criteria

- [ ] `rank`: exact name (case-insensitive) first, then prefix, then word-start match (each query word matches the start of a `_`/camel-case part, in order: `ord li` → `order_lines`, `OrderLines`), then substring; ties by shorter name, then schema
- [ ] the palette is a centered window with a search box (focused on open), up to 20 results showing kind icon, `schema.name`; Up/Down/Enter/Esc
- [ ] Enter on a table or view → `SelectTop`; Shift+Enter → `Definition`; Ctrl+Enter → `InsertName("[s].[n]")`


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
