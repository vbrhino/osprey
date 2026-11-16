# Review brief Y-30 — facet: test-coverage

You review ONE facet of card Y-30. You do not fix anything; you do not commit.

## The card
## Story

As a Belgian user, I want numbers with a decimal comma and dot thousands, dates as I read them and NULL drawn my way, so that results read naturally and paste into Excel as numbers.

## Scope

- `Preferences` ▸ `Grid` ▸ `Numbers`: `1,234.56` / `1.234,56` / `1234.56` (default); `Dates`: `2026-11-16` (default) / `16/11/2026`; `NULL`: `NULL` (default) / `∅` / empty
- the grid and the plain copy (Ctrl+C TSV) use them

## Out of scope

- CSV/JSON export, Copy as INSERT / IN-list / Markdown / JSON, the cell viewer's raw value: they keep the canonical SQL form
- time zones

## Acceptance criteria

- [ ] test: with `1.234,56`, a decimal `1234.5` shows `1.234,5`, a bigint `1234567` shows `1.234.567`, an int column holding a year `2026` shows `2.026` (all integer columns group), a varchar `1234.5` shows unchanged
- [ ] test: with `16/11/2026`, a date shows `16/11/2026`, a datetime2 `16/11/2026 14:03:07.1234567`; time-only and datetimeoffset keep their time and offset parts
- [ ] test: Copy as INSERT and the JSON export of the same rows produce exactly the text they produce with the defaults
- [ ] test: Ctrl+C TSV of a selection uses the chosen formats; NULL `empty` copies an empty field
- [ ] kittest: NULL `∅` draws `∅` in the weak colour; switching formats redraws open results without re-running the query
- [ ] perf: with the defaults the grid does no per-cell work beyond today's (formatting returns the borrowed text); the 1M-row grid bench stays within 5% (release)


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

# Y-30 review — test-coverage (r1)

Read the diff only; did not run cargo. Criteria 1-3 and the kittest redraw/∅ part of 5 are covered by tests that fail on a real break. Gaps:

1. `src/ui/app/view.rs:336` (`ensure_widths` + `width_formats` reset) — no test. Delete the `clear()` and every test still passes: grid texts are asserted, widths are not. Why it matters: after a format switch columns keep widths sampled for the old format, so `1.234.567` truncates or the column stays too wide. Needs an App-level test: sample, switch the format, assert `app.widths` changed.
2. `src/ui/grid.rs:130` `column_widths` with a non-default `CellFormat` — never tested. Every test passes `CellFormat::default()`. Untested: the formatted text sets the width (Dot grows `1234567` from 7 to 9 chars), and NULL width follows `formats.null.text()` (`∅` is 1 char, `Empty` is 0). The old test `null_counts_as_four_characters` only covers the default. A bug that measures canonical text or hardcodes 4 passes.
3. `src/ui/grid.rs` single-cell Ctrl+C fallback in `copy_shortcut` (the `else if let Some(current)` branch with `column_type(types, …)`) — no test. Same for the row copy (Ctrl+Shift+C row → `picked_tsv` with formats), `copy_menu`, and `row_tsv(.., non-default)`. Only the block-selection path is tested with formats. A single cell that skips the format, or a NULL cell that copies `∅` instead of an empty field, goes unnoticed. AC4 says "Ctrl+C TSV of a selection"; the single cell is the most common selection.
4. AC4 "NULL `empty` copies an empty field" — the test uses `NullDisplay::Symbol`. The `Empty` choice is never copied or drawn. Nothing asserts that `Empty` draws nothing in the grid (the `!text().is_empty()` branch at `grid.rs:~491`), and there is no menu test that picks `empty`. Add `Empty` to the copy test and to the menu test.
5. `src/model/format.rs` `display`/`number`, independence of the formats — untested. Dot numbers with `Iso` dates must leave a `date` column ISO (`day()` early return). A `Dot` format must leave `Time` and `Other` alone. Only the dates-only/Integer borrow is asserted.
6. `src/model/format.rs` `number()` grouping edge cases — the grouping loop has two paths. Tested: lengths 1, 2, 4, 7 (head 1). Untested: a whole part with `len % 3 == 0` (`"123456"`, `"100000"` → `100.000`, head = 0, where the `group_start > 0` guard matters), `"-0.5"`, `"0.5"`, `"1000"`. Likewise for `Comma` + negative, and `"1234."` (trailing point → falls back).
7. `src/model/format.rs` `day()` malformed input — untested. Nothing feeds a short, non-ISO or non-ASCII text through a Date/DateTime column (an ES `date` field may hold anything). `&text[8..10]` / `&text[..4]` slice by byte after only the ASCII checks at 4 and 7; a multi-byte char at byte 9 (`"2026-11-1é…"`) cuts mid-char → probable panic in the render path. Add `"2026-11"`, `"abc"`, `""`, `"2026-11-1é"`, `"0001-01-01"` cases and fix if it panics.
8. `src/model/format.rs` `a_server_type_keeps_its_kind_…` — misses most of the mapping: `money`, `smallmoney`, `numeric`, `datetimeoffset`, `time`, `smalldatetime`, `date`, `real`, ES types (`date_nanos`, `scaled_float`, `unsigned_long`). The first test's "and `money` groups like `decimal`" asserts `ColumnType::Decimal` again, a duplicate of its earlier assert that never touches `money`. Drop that assert; assert `parse("money")` etc. instead. A typo in the `datetimeoffset` arm currently passes.
9. AC2 "time-only and datetimeoffset keep time and offset" — the unit test uses a hand-written `"… +01:00"` string; nothing ties it to what the DB thread writes. Check the real offset text (`src/db`) and use it, or the test can pass while production text is not matched. No test uses `datetime`/`smalldatetime` text (no fractional part).
10. `src/model/export.rs` `write_tsv` formula guard — the comment says "the guard reads the canonical text" but no test checks a guarded text cell or a negative number in a numeric column with Dot (`-1234` must be `-1.234` with no `'` prefix). The guard-with-format path is untested.
11. `src/store/settings.rs` unknown-value fallback — only `numbers = 'euro'` is covered; `dates` and `null` bad values fall back untested (a wrong `.unwrap_or_default()` wiring on those two would not fail). Low.
12. AC6 perf — `perf_frames.rs` only got signature updates; no case draws a non-default format, and no bench numbers are recorded. The only automated guard is `the_default_format_returns_…Borrowed`, which covers `display`, not that `show_grid` stays on the `is_canonical` branch. Acceptable if the release bench was run and noted on the card; otherwise state the numbers.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
