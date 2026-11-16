# Review brief Y-30 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-30 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; no `#[allow]`; no `unwrap()` outside tests; new items carry one-line `///`.

## Findings

- src/model/format.rs `day` (~l.190-205) — `&text[..4]`, `&text[5..7]`, `&text[8..10]` slice by byte index after only a byte-length and ASCII-`-` check. Bytes 4 and 7 being `-` make 4..7 safe, but 10 is not guaranteed to be a char boundary: a `date`/`datetime` cell like `2026-11-1日…` (ES `date` fields carry arbitrary source strings) panics in the paint loop and in copy. Fix: `text.get(0..4)` / `get(5..7)` / `get(8..10)` (or check `bytes[..4]`, `bytes[5..7]`, `bytes[8..10]` with `is_ascii_digit`), and `text.get(10..)`. Add a one-line test with a multi-byte tail. A panic on server-supplied text in the UI thread is a real defect.
- src/ui/grid.rs NULL branch (`if !view.formats.null.text().is_empty() { ui.weak(view.formats.null.text()) }`) — calls `text()` twice per NULL cell; hoist once (`let null = view.formats.null.text();`). Hot path, trivial.
- src/model/format.rs `NullDisplay::entry` vs `text` — `"NULL"` / `"∅"` duplicated in two matches; `entry` could be `match self { Empty => "empty", _ => self.text() }`. Taste.
- src/ui/app/view.rs `show_grid_preferences` — three copy-pasted `for … radio_value … clicked → save_preferences; ui.close()` loops. A small generic helper (`fn choices<T: Copy + PartialEq>(ui, value: &mut T, all: &[T], entry: fn(T) -> &'static str) -> bool`) removes ~25 lines. Taste.
- src/ui/grid.rs `column_types` / src/model/export.rs `write_tsv` — `ColumnType::parse` allocates a lowercase `String` per column; `column_types` runs every frame while a non-default format is active. Cheap but avoidable: `eq_ignore_ascii_case` matches or cache the types per result. Not a defect (default path allocation-free, which the card requires); `write_tsv` also parses types for every file export where `formats` is the default — skip when `formats.is_canonical()`.
- src/ui/grid.rs `copy_shortcut` single-cell branch — `unmarked(..)` then `display(..).into_owned()`: allocates twice for a non-canonical format. Minor.

## Verdict

The one `day` slicing issue is a reachable panic; the rest is taste.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
