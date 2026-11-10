# Review brief P-11 — facet: code-guidelines

You review ONE facet of card P-11. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to export or copy results as CSV, TSV, JSON, Markdown or INSERT statements, so that data goes into tickets, spreadsheets and scripts.

## Scope

- `src/model/export.rs`: `Format`, `export`, tests

## Out of scope

- dialogs and clipboard (P-12, P-14)

## Acceptance criteria

- [ ] CSV: RFC 4180 — header row; a field with `,`, `"`, CR or LF is quoted and `"` doubled; NULL is an empty field; lines end in `\r\n`
- [ ] TSV: header row; tab, CR, LF in a value become a space; NULL is empty; lines end in `\n`
- [ ] JSON: an array of objects keyed by column name, NULL as `null`, all values as strings (cell text is already formatted); duplicate column names get `_2`, `_3`
- [ ] Markdown: header, `---` row, `|` in values escaped as `\|`, newlines as `<br>`; NULL as `NULL`
- [ ] INSERT: one `INSERT INTO <table> ([c1], [c2]) VALUES (N'…', NULL);` per row, `'` doubled, column names through `quote_ident`
- [ ] `rows: Some(range)` writes only that range; the writer streams row by row (no whole-output `String`)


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
