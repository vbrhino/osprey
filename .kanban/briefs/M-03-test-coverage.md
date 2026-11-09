# Review brief M-03 — facet: test-coverage

You review ONE facet of card M-03. You do not fix anything; you do not commit.

## The card
## Story

As the grid, I want all cell text of a result in one contiguous arena with a NULL bitset, so that a million rows cost one allocation per growth step instead of one per cell.

## Scope

- `src/model/result.rs`: `ColumnMeta`, `CapacityError`, `ResultSet` and tests

## Out of scope

- formatting of SQL values (M-04)
- a test that actually fills 4 GiB (too large for a unit test)

## Acceptance criteria

- [ ] cells pushed for 2 columns × 3 rows read back via `cell(row, col)` in row-major order, including multi-byte UTF-8 text
- [ ] a NULL cell (`write` returns false) reads `None`; an empty string reads `Some("")`
- [ ] `row_count()` counts complete rows only (5 cells pushed into 2 columns → 2)
- [ ] `append` keeps every cell and every NULL of both sides, also when `self` holds a cell count that is not a multiple of 64 (bitset shift)
- [ ] `append` of an empty `ResultSet` leaves `self` unchanged
- [ ] `push_cell`/`append` return `CapacityError` instead of overflowing when text would exceed `u32::MAX` bytes (checked with `u32::try_from`)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
