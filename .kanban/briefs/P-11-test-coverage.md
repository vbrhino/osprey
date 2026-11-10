# Review brief P-11 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-11 review — test-coverage, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test --lib export` (8 passed). Diff `build...HEAD`: `src/model/export.rs` only.

## Findings

- `src/model/export.rs:152-154` + test `rows_range_writes_a_slice_and_clamps_past_the_last_row` (l.447) — JSON is the only format whose output depends on the range start (`row > first` decides the `,`), yet JSON is only tested with `0..n` and the empty `3..3`. Mutant `row > 0` survives every test and makes `Some(1..3)` emit `[,{…},{…}]`, invalid JSON. Add a JSON case with a non-zero start and ≥2 rows, e.g. `Some(1..3)` → `[{"n":"2"},{"n":"3"}]`.
- `src/model/export.rs:175-191` + test `json_suffixes_duplicate_column_names` (l.401) — the suffix can collide with a real column: columns `v, v_2, v` give keys `v, v_2, v_2`, so a column is lost — the exact failure the AC ("duplicate column names get `_2`, `_3`") exists to prevent. No test covers a name that already looks like a suffix; adding one (`["v","v_2","v"]` must yield three distinct keys) exposes a real defect.
- AC "the writer streams row by row (no whole-output `String`)" — no test. `export_reports_a_writer_that_fails_halfway` (l.460) does not cover it: an implementation that builds the full output in a `String` and calls `write_all` once fails identically there. Add a writer that records the largest single `write` (or bytes written before the last row is reached) and assert it stays bounded by one row, over a result set of many rows.
- `src/model/export.rs:103` — CSV quoting on a bare CR is untested: the only CR value (l.351) also has `\n`, so dropping `'\r'` from the quote set survives. Add a value `"a\rb"` → `"\"a\rb\""`.
- `src/model/export.rs:234` — Markdown bare CR → `<br>` is untested: the test value `p\nq\r\nr` (l.418) only hits `\n` and `\r\n`. Mutant that drops `b'\r'` from the third arm survives and leaves a raw CR in the table. Add `"a\rb"` → `a<br>b`.
- `src/model/export.rs:84,117,199` — header escaping is untested in CSV, TSV and Markdown: replacing `csv_field`/`tsv_field`/`markdown_cell` on the column name with a raw write survives. Column names like `a,b` or `x|y` come from aliases; one header case per format (or one combined test) catches it.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
