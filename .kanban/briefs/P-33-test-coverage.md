# Review brief P-33 — facet: test-coverage

You review ONE facet of card P-33. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Explain (actual) to show the plan of the statements that ran, so that I can see where the time went.

## Scope

- `src/db/worker.rs`: the `Plans::Actual` path (`SET STATISTICS XML ON` … `OFF`). The run streams its result sets and ends `done`, but no `Plan` event arrives; the estimated path works.

## Out of scope

- the estimated path, the plan parser, the UI

## Acceptance criteria

- [ ] live `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement` passes
- [ ] live `a_plan_with_a_failing_batch_still_turns_its_request_off` passes for `actual = true` and `false`
- [ ] the full live suite on 127.0.0.1:14330 is green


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
