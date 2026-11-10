# Review brief P-12 — facet: test-coverage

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

# P-12 review — test-coverage, round 1

Checked: `git diff build...HEAD` (b31617e). `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` all pass (288 passed).

## Findings

- `src/ui/grid.rs:179` `arrow_move` — no test. **AC3 has no test that would fail if it broke.** Bugs nothing would catch: the up and down steps swapped, missing `.min(rows - 1)`/`.min(cols - 1)` clamps (Down on the last row or Right on the last column moves out of bounds), a key that moves both axes, or modifiers not checked (Shift+Arrow also moving). The repo already tests egui input headlessly (`src/ui/run_gate.rs:431` `raw_input` + `Context::run`). You could also pull the step out into a pure `fn step(current, dr, dc, rows, cols) -> Selection` and test edges and corners there.
- `src/ui/grid.rs:197` `copy_shortcut` — no test. **AC2 has no test that would fail if it broke.** egui's `consume_shortcut` ignores an extra Shift, so a plain Ctrl+C shortcut also matches Ctrl+Shift+C. The code only works because the row shortcut is checked first. Reordering the checks, or dropping the `!row &&` guard, would make Ctrl+Shift+C copy the cell, and no test would notice. The "NULL → empty" rule for a single cell (`unwrap_or_default()`) is untested too: a change to `NULL_TEXT` or `rs.cell(..)` would paste `NULL`. To test it: run a `Context` frame with a `Key::C` event and the Ctrl or Ctrl+Shift modifiers, then assert the `OutputCommand::CopyText` in `platform_output`. Cover the cell, the row and a NULL cell.
- `src/ui/grid.rs:296` `row_tsv_escapes_what_would_move_or_split_a_field` — the escaping half repeats the input (`"x\ty"`, `"p\r\nq\rr\ns"`) and the expectation of `src/model/export.rs:367`. It catches no bug in `row_tsv` that `row_tsv_leaves_null_empty_and_a_missing_row_blank` doesn't already catch: header kept, trailing newline kept, wrong row. Minor: keep one value with a tab to prove that `row_tsv` goes through `export`'s rules (AC4) and drop the rest, or leave it as is.

## Covered

- AC4 `row_tsv`: both tests fail on a kept header, a kept trailing newline, an off-by-one row, NULL written as text, or a panic on a missing row.
- AC1 click and highlight live in `show_grid`, which the brief exempts.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
