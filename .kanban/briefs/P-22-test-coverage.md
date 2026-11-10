# Review brief P-22 — facet: test-coverage

You review ONE facet of card P-22. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want my editor tabs back after a restart, so that work in progress survives closing the app.

## Scope

- `src/store/tabs.rs`: `SavedTab`, `tabs`, `save_tabs`, tests

## Out of scope

- tabs UI (P-23)

## Acceptance criteria

- [ ] `save_tabs` replaces all rows in one transaction, positions 0..n
- [ ] `tabs()` returns them by position
- [ ] saving an empty list clears them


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

# P-22 review: test-coverage (r1)

`cargo test -q` passes.

## Findings

- src/store/tabs.rs:112 (tests module) — no test for "in one transaction". Replace `unchecked_transaction()` with plain `execute` calls and all four tests still pass. A failure mid-save would then leave the old tabs deleted and the new ones half written. Why it matters: this is the one explicit atomicity criterion. Fix: a test that creates a `BEFORE INSERT ON tabs` trigger with `RAISE(ABORT)` on a chosen title. Save `[ok, bad]` over existing rows, assert `save_tabs` returns `Err`, then assert `rows()` still holds the previous tabs.

## Checked, no finding

- Replace semantics: `save_tabs_replaces_the_tabs_saved_before`. It fails if the DELETE is dropped.
- Positions 0..n in order: `save_tabs_numbers_its_rows_from_zero_in_the_given_order`. It fails on a 1-based or gapped numbering.
- `tabs()` by position: `tabs_returns_the_saved_tabs_by_position`. Rows are inserted out of position order and with titles that sort differently, so it fails on ordering by rowid or by title.
- Empty list clears: `saving_an_empty_list_clears_the_saved_tabs`.
- A title/sql swap in `row_to_tab` or in the INSERT is caught by the assertions that compare `tabs()` with the saved values.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
