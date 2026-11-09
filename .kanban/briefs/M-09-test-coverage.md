# Review brief M-09 — facet: test-coverage

You review ONE facet of card M-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to scroll a million-row result smoothly, so that big results are as usable as small ones.

## Scope

- `src/ui/grid.rs`: `column_widths`, `show_grid`, tests for `column_widths`

## Out of scope

- sorting, filtering, selection, copy
- computing widths per frame (the caller caches them)

## Acceptance criteria

- [ ] `column_widths` uses the larger of header and cell length in chars (not bytes: `é` counts 1)
- [ ] a NULL cell counts as 4 chars (`NULL`)
- [ ] only the first `sample_rows` rows are measured
- [ ] each width is `chars * char_width` clamped to `[min, max]`
- [ ] `show_grid` renders a row-number column plus one column per result column with `TableBuilder ... body(|b| b.rows(..))`, so only visible rows are laid out (checked by the overseer at 1 M rows)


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

# M-09 review — test-coverage, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` green (5 grid tests).

Per criterion:
- header vs cell, chars not bytes: covered (`width_follows_the_longer_of_header_and_cell`, `width_counts_characters_not_bytes`: byte count gives 10, not 7).
- NULL = 4 chars: covered (`null_counts_as_four_characters`: 0-length NULL gives 4, not 8).
- first `sample_rows` only: covered, including off-by-one (sample 1 → 1, sample 2 → 20).
- `chars * char_width` clamped: covered (char_width 2.0 / 8.0, both clamp ends).

## Findings

- src/ui/grid.rs:119 (`width_follows_the_longer_of_header_and_cell`) — no test catches a wrong column index in the cell lookup. Mutating `rs.cell(row, col)` to `rs.cell(row, 0)` passes all 5 tests: in this test col 1's header (18) already beats col 0's cell (15), and every other test has one column. Same for a row/column stride bug, since no test has more than one row *and* more than one column. — Each column measures its own cells, and this is the one per-column behaviour of `column_widths`. Fix: a 2×2 case where each column's width comes from its own cell, wider than its header and different from the other column's cell, e.g. `["a","b"]`, `[Some("xx"), Some("y"), Some("z"), Some("wwwwww")]` → `[2.0, 6.0]`.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
