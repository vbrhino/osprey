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

KANBAN-DONE P-20
