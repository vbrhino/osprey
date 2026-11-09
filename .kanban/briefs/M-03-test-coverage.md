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

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# M-03 review — test-coverage, round 1

Checked: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (5 passed, 1 ignored). Ignored capacity test run separately (`--release -- --ignored`): passes in 0.8 s.

## Findings

- `src/model/result.rs:221` (`append_keeps_every_cell_and_null_of_both_sides`) — `other` holds 5 cells, all landing in word 1 of `self`'s bitset (indices 70–74), so the shifted bits never cross a 64-bit word boundary and never land in a word `self` has not allocated yet. — Two plausible bugs on the AC's "bitset shift" edge pass the suite:
  1. `null_bit` indexing `nulls[index / 64]` instead of `.get(...)`: after `append`, `nulls` is shorter than `ends` whenever `other`'s trailing cells are non-NULL past `self`'s last word. `cell()` then panics in production, but no default test reads such a cell.
  2. A word-wise shift of `other.nulls` (the obvious optimisation of the bit loop) that drops the carry into the next word.
  Fix: give `other` enough cells (e.g. 70) that its cells run past index 128, with a NULL on each side of that boundary and non-NULL cells after the last allocated word. Then read every cell back as the test already does.

- `src/model/result.rs:271` (`capacity_error_instead_of_wrapping_offsets`) — `#[ignore]`, so the default suite never checks the `CapacityError` AC. The card puts a 4 GiB fill out of scope, so this is acceptable. Note only: the overseer's verify gate should run `cargo test --release -- --ignored` once per card touching `ResultSet`, or the test can rot unseen. Not a rework reason.

Remaining ACs (row-major + UTF-8 read-back, NULL vs `Some("")` + truncation of a rejected write, `row_count` floor + zero columns, empty `append` unchanged) each have a test that fails on the obvious bug: column-major indexing, char offsets, a missing truncate, a missing null bit, divide by zero, or a re-based empty append.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
