# P-09 review — test-coverage, round 2

Scope: the round-1 findings, against 4359132. `cargo fmt --check`, `clippy -D warnings` and `cargo test` are green (13 run_gate tests).

- Cancel button: **fixed**. `cancel_button_answers_no` clicks the drawn Cancel label and asserts `Some(false)`. It fails if Cancel answers `Some(true)` (the test asserts `Some(false)`) or is dropped (`None`).
- Override title: **fixed**. `dialog_names_its_question_for_its_kind` checks both kinds by exact match on the drawn heading. A shared or swapped `title` fails it.
- The `…` at the ten-line cut: **fixed**. `dialog_cuts_the_script_at_ten_lines` runs 12 lines (cut, `…`, no `SELECT 11`) and exactly 10 lines (`SELECT 10` kept, no `…`). An unconditional `…` fails it, and so does an off-by-one in `take`.
- New defects: none. The `click` helper is the Confirm test's original code, moved and given a parameter. `dialog_of` and `script` only build inputs.

## Findings

None.

VERDICT: accept
KANBAN-DONE P-09
