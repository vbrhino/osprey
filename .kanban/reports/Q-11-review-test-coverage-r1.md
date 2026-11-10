# Q-11 review — test-coverage (r1)

Ran: fmt, clippy -D warnings clean; `cargo test --lib filter_bar` 7/7 pass.

Each criterion maps to a test that fails if the behaviour breaks:
- operator list per kind: `each_kind_lists_the_operators_it_answers`
- chip parts and one X per chip: `every_filter_draws_its_own_chip_with_column_operator_and_value`
- Enter returns Apply: `enter_in_a_value_box_asks_to_apply`
- Apply button, Clear button: `apply_runs_and_clear_drops_every_filter`
- X returns `Remove(i)`: `the_mark_of_a_chip_asks_to_drop_that_filter`
- `focus = Some(i)`: `focus_gives_the_named_chip_the_keyboard`
- value box hidden for IsNull: `a_null_test_keeps_its_value_box_away`

Findings (all minor, none a defect in this facet):

1. src/ui/filter_bar.rs:~370 — `a_null_test_keeps_its_value_box_away` covers only IsNull. `takes_value` also excludes IsNotNull; dropping it from the `matches!` would pass. Cheap fix: loop over both ops.
2. src/ui/filter_bar.rs:~340 — Enter test only covers the focused box. Nothing checks that Enter with no value box focused returns `None`, so removing the `lost_focus()` guard would pass. Also untested: Enter in the second chip's box.
3. src/ui/filter_bar.rs:~79 — empty `filters` returns `None` and draws nothing; no test (documented in the docstring).
4. src/ui/filter_bar.rs:~110 — the per-chip `push_id` comment claims that after a chip is dropped, later boxes do not inherit its cursor and text. No test removes chip 0 and checks that box 1 stays its own. Plausible regression, hard to test; park it.
5. `Remove` is tested for index 1 only. An off-by-one would be caught, but a hardcoded `Remove(1)` would not. Low value.

VERDICT: accept

KANBAN-DONE Q-11
