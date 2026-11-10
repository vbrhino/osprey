# Review brief P-20 — facet: test-coverage

You review ONE facet of card P-20. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a readable plan tree with the expensive operators standing out, so that I see at a glance what to fix.

## Scope

- `src/ui/plan_view.rs`: `show_plan`, `cost_share`, tests

## Out of scope

- a graphical plan diagram (later)

## Acceptance criteria

- [ ] `cost_share` = own_cost / total, clamped to 0..=1; total 0 → 0
- [ ] `show_plan`: the statement (first line, hover full), then a collapsing tree, all open; each node: op (logical in weak text when it differs), object, `est rows` / `actual rows` (actual in red when > 10× or < 0.1× the estimate), a cost bar with %; nodes ≥ 25% in bold; warnings as ⚠ with text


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

# P-20 review — test-coverage, round 1

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all green (490 passed).

## Findings

- src/ui/plan_view.rs:101 (`rows_are_off`) — no test at the 10× / 0.1× boundary. The criterion is strict (`> 10×`, `< 0.1×`). A mutation `>`→`>=` or `<`→`<=` passes every test: the red tests use 100× and 0.001×, the near case 5×. Add exactly 10× and exactly 0.1× (not red) and just beyond them (red).
- src/ui/plan_view.rs:100 — the doc says "a tenth or less" but the code and criterion say strictly below a tenth. Fix the doc; the boundary test above pins the behaviour.
- src/ui/plan_view.rs (`rows_are_off`) — estimate 0 is untested. `actual > 0` with est 0 is red, and est 0 / actual 0 is not red. A drawn plan can have `estimated_rows == 0.0`, so a change in the zero handling goes unnoticed.
- src/ui/plan_view.rs:108 (`rows`) and the `est … rows` text — never asserted. `est 5.0 rows` / `est 100 rows` and the one-decimal rule are untested. Nothing fails if `est` is dropped or shows the wrong value. Two cases (<10 and ≥10) cover it. `rows` is a pure helper, so it is not exempt.
- src/ui/plan_view.rs:61 — `actual_rows: None` is untested: no "actual" run may be drawn. Every test either sets actual or ignores the text. Add one negative assertion.
- src/ui/plan_view.rs:47 / test `an_expensive_node_is_drawn_strong` — the criterion says "in bold"; the test and code only use `strong_text_color`, a colour, not a weight. The test passes whether or not the node is bold. Either the implementation or the criterion is out of line; the test cannot tell.
- tests `cost_share_*` — no plain mid-range case (e.g. 2.5 of 10 → 0.25) at the unit level. The bar test covers it indirectly, so low priority.

## Tests that catch nothing
None. The clamp, zero-total, first-line/hover, open-by-default, weak-logical, red-rows, percent and warning tests each guard a distinct plausible bug.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
