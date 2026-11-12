# Review brief F-14 — facet: test-coverage

You review ONE facet of card F-14. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to filter rows of any result, so that I find the row I need in a big result.

## Scope

- Ctrl+F on a grid → filter box; non-matching rows hidden via a row index like the local sort, computed on a thread; `312 of 1 204 000`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] 1 000 000 rows filter in under 1 s release (perf scenario)
- [ ] clearing restores order and sort; copy and export follow the filter (tested)
- [ ] case-insensitive by default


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

# F-14 review — test-coverage (r1)

Ran `cargo test -q filter`: 44 pass. Findings:

1. src/ui/app/filter.rs:261 — `grouped` (`1 204 000` format) has no test — the card names this exact display; an off-by-one in the thousands separator (`1 000`, `100`, `0`, `1000000`) goes unnoticed. Test needs only a pure unit test.
2. src/ui/app/tests/filter.rs (whole file) — clearing is only tested via Esc. Criterion "clearing restores order and sort": emptying the text (`wanted_filter` → None → `filtered = None`), and the X button, are untested. A bug where an emptied box keeps the old answer (hidden rows) passes all tests.
3. src/model/filter.rs:128 — comment says "accents fold too" but the test asserts `école` does NOT match `ecole`. Test passes but states the wrong contract; fix comment. Also no case: non-ASCII cell + ASCII needle (`(false, _)` arm with `ascii=true`, e.g. cell `Éa`, needle `A`), nor ASCII cell + non-ASCII needle returning false. A bug swapping/merging those arms is not caught.
4. src/model/filter.rs (tests) — `base` containing an index ≥ `row_count`, or `base` shorter/longer than the set, is untested; the `< rs.row_count()` guard and `.min()` are untested defences.
5. src/model/filter.rs `a_big_set_filters_like_a_small_one` — ASCII-only cells, a one-column set; the threaded path with `base` (`Some`) and the non-ASCII slow path are unexercised. A chunk-offset bug with `base` passes.
6. examples/perf_core.rs:226 — the 1M-row perf scenario (criterion 1) discards the result: nothing checks that `éa` actually matches rows in the generated data. If the generator never produces `é`, the scenario measures a scan with zero hits and the budget is still green; also the slow path may be bypassed for most cells. Assert a non-zero, non-full match count.
7. src/ui/app/aggregate.rs:26,75 + src/ui/app/export.rs:213 — aggregate is keyed on the filter serial, and the cell-selection → source row mapping goes through the filtered order. No test: selection/aggregate under a filter (wrong rows summed / copied cell from the unfiltered row) and aggregate invalidation on filter change both go uncaught. `source_row` under a filter is the most plausible regression.
8. src/ui/app/filter.rs:172 `sync_filter` / `drain_filters` — stale answers (needle changed or rows/sort changed while a thread runs), `same_rows` dropping the old answer, and "no filtering while `Status::Running`" are untested. Stale-answer handling is the core race of an async filter; a bug applying an old answer to new text passes.
9. src/ui/app/filter.rs:104 — Ctrl+F restriction to `Set`/`Pinned` tabs untested (Ctrl+F on Plan/messages tab must not open the box); no test that Ctrl+F re-focus keeps typed text.
10. src/ui/app/tests/filter.rs `sorting_a_filtered_set_orders_the_kept_rows` — the expected `[2,0,3]` is also what you get if the sort ignores the filter and the filter is re-run on the sorted base; the test cannot tell the two paths apart, and it does not assert the sort arrow (view.rs `local` logic) while filtered. Also the count text `N of M` is only asserted for `3 of 4`, not the `…` placeholder or the grouped form.
11. src/ui/app/tests/sort.rs:4 — only mechanical `order_of` signature update; fine, no finding.

Not a finding: `export`/`copy` follow the filter (covered, incl. sort order kept); case-insensitive default covered at model and app level.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
