# Review brief F-13 — facet: test-coverage

You review ONE facet of card F-13. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want count, sum and average of selected cells in the status bar, so that I check numbers without a query.

## Scope

- status bar: count, distinct, sum, avg, min, max of the selection

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] numeric cells give sum and avg; mixed cells give count only; NULLs excluded (tested)
- [ ] a 1 000 000-cell selection is computed off the UI thread or incrementally without stalling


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

# F-13 review — test-coverage (r1)

Suite passes (`cargo test -q`). Findings:

1. src/model/aggregate.rs:164 (tests) — no multi-column block test. Every model and app test uses one column, so a bug in `cols` handling (only first column, off-by-one end, ignored range) passes. The status bar sums rectangles; the 2-D case is untested.
2. src/ui/app/aggregate.rs:80 — reversed corners untested. `from.row.min(to.row)..max+1` (and cols) is only exercised with from <= to. Swapping to `from..to+1` passes every test; Shift+Up/Left or Shift-click above the anchor would then sum nothing. Same for `in_block` (src/ui/grid.rs, no direct test, also no reversed-corner test, and the highlight is never asserted).
3. src/ui/app/aggregate.rs:42 `drain_aggregates` — stale-answer discard untested. A test that changes the block (or sort/query) before the old thread answers and asserts the old result is not filed would catch dropping the `*asking == answer.asking` check; nothing does.
4. src/ui/app/aggregate.rs:53 `track_aggregate` — recompute on change untested: no test that a new extent, a sort (`sorted`), or a new `query_id` starts a new thread/clears the result. Removing `sorted` or `query_id` from `Asking` leaves all tests green (stale sums after sort/rerun).
5. src/ui/app/aggregate.rs:97 `aggregate_text` — hiding when `asking.tab`/`asking.slot` differs from the one on screen untested.
6. src/model/aggregate.rs — number edge cases missing: negatives (min/max init with INFINITY, sign), whitespace-trimmed `" 5 "`, text first then numbers (`numeric` flag latching), all-text block distinct. `mixed_cells_give_count_only` doesn't assert `distinct`; first test only asserts distinct for numbers. `describe` positive path (min/max/avg text) is asserted only through one app test with loose `contains` on sum/avg; min/max never.
7. src/ui/grid.rs (arrow_move) — Shift+arrow when a block already exists (growing from `extent`, not `current`) and plain arrow while a block exists (`Extend(None)` plus selection move from `extent.unwrap_or(current)`) are untested; the plain-arrow case moves from the far corner, not the selected cell, which no test pins either way.
8. Acceptance 2 (1 000 000 cells off UI thread): only indirectly covered by the 3-cell app test (proves a thread answers). No test pins that `track_aggregate`/frame does not compute inline (e.g. frame returns with `result == None` for a large set before drain). Removing the `thread::spawn` and computing inline would keep all tests green. The "computing…" state is never asserted.
9. src/ui/app/tests/aggregate.rs — the end-of-test `extent = None` check conflates two causes; fine, but app test only covers col 1 / unsorted, so the sort-order mapping through `order_of` in the app is untested (model test covers `order` only).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
