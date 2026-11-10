# P-20 — implement report (r2)

Rework after the r1 reviews (architecture: accept, code-guidelines: accept, test-coverage: rework).

## Changed

- `src/ui/plan_view.rs` (only file):
  - `rows_are_off` doc now matches the code: "more than ten times the estimate, or fewer than a
    tenth of it" (was "a tenth or less").
  - `format!("  actual {actual} rows")` and `format!("  est {est_rows} rows")` — inline args, as the
    neighbouring calls.
  - four new tests, all through `show_plan` (no private-helper tests):
    - `rows_are_red_only_past_ten_times_the_estimate` — exactly 10× and exactly 0.1× stay normal,
      201/20× and 69 of 700 go red.
    - `rows_out_of_an_estimate_of_none_are_red` — est 0 with 5 rows red, est 0 with 0 rows not.
    - `the_estimate_keeps_its_fraction_only_when_it_is_small` — `est 5.0 rows` and `est 100 rows`.
    - `an_estimated_plan_shows_no_actual_rows` — no "actual" run when `actual_rows` is None.
  - `the_bar_shows_the_cost_share_in_percent` now also asserts `cost_share(&node, 10.0) == 0.25`
    (the mid-range unit case the review asked for).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `494 passed; 0 failed; 4 ignored` (lib), doc-tests and
integration runs ok. 13 tests in `plan_view`.

Mutation check (each reverted after running): `>`→`>=` and `<`→`<=` in `rows_are_off` fail the two
boundary tests; `rows` threshold 10→1000 and dropping the `est` label fail the estimate-text test;
forcing `actual_rows` to `Some(0)` fails the estimated-plan test.

Committed: `f762f61 P-20: pin the row-estimate boundary, the estimate text and the doc wording`.

## Left open

- "nodes ≥ 25% in bold" is drawn as `visuals.strong_text_color()`, not a bold weight: egui 0.37 ships
  only `Ubuntu-Light` (no bold face) and this card may not add a dependency or a font asset. The test
  `an_expensive_node_is_drawn_strong` pins the threshold (25% strong, 24% normal). If real weight is
  wanted, a bold font has to be registered in the app's `FontDefinitions` — an arbiter/overseer call,
  and app-side work (P-21), not this file.
- Cost bar sits in the node's collapsing body, so a node the user collapses hides its own bar; every
  branch opens by default. Architecture review noted this as acceptable for the card.
- Nothing wires `show_plan` into `ui/app.rs` yet (P-21 per architecture.md).

KANBAN-DONE P-20
