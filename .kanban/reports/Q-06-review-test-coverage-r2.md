# Q-06 review — test-coverage (r2)

`cargo test -q`: 669 passed, 0 failed.

r1 findings:
- Pill colour — fixed: `the_bar_pills_the_environment_in_the_profile_colour` asserts a rect outlined in `profile_color` (custom colour, different from the environment's).
- Confirm-writes toggle — not new work, but covered: `tests/gate.rs:285-409` already draws the bar and asserts the label (on/off) and clicks it through `show_connection`. My r1 claim of "no test" was wrong. No finding.
- Non-production lines — fixed: loops over every non-production `Environment` with the same custom colour; production with a custom colour pinned.
- Panel fill — fixed: asserts the widest rect (the bar) is filled with `panel_fill`.
- Strong-text trivia assertion removed.

No new defect in the changed tests.

VERDICT: accept

KANBAN-DONE Q-06
