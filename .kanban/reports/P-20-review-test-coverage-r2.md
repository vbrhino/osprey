# P-20 review — test-coverage, round 2

Ran fmt, clippy `-D warnings` and `cargo test -q`: all green (494 passed). Re-reviewed f762f61 only.

## Round-1 findings

- Boundary 10× / 0.1× — fixed. `rows_are_red_only_past_ten_times_the_estimate` pins exactly 10× (100/10) and exactly a tenth (90/900) as not red, and 201/20 and 69/700 as red. The `>` / `<` to `>=` / `<=` mutations now fail. The values are exact in f64.
- Doc wording — fixed ("more than ten times the estimate, or fewer than a tenth of it").
- Estimate 0 — fixed. `rows_out_of_an_estimate_of_none_are_red` covers 0 estimated with 5 actual (red) and 0 with 0 (not red).
- `est … rows` text and `rows()` — fixed. `the_estimate_keeps_its_fraction_only_when_it_is_small` asserts `est 5.0 rows` and `est 100 rows`.
- `actual_rows: None` — fixed. `an_estimated_plan_shows_no_actual_rows` asserts that no "actual" run is drawn.
- `cost_share` mid-range — fixed. `assert_eq!(cost_share(&node, 10.0), 0.25)` added.
- "Bold" vs `strong_text_color` — unchanged. egui draws strong as a colour, and the test pins the 25% / 24% threshold. This is an interpretation of the criterion, not a coverage gap, so I don't count it.

## New defects from the fix
None. The format-string inlining in `operator_line` is behaviour-neutral, and the new tests each guard a distinct bug.

VERDICT: accept

KANBAN-DONE P-20
