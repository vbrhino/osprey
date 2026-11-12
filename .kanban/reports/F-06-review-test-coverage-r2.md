# F-06 review — test-coverage (r2)

fmt, clippy (-D warnings) and `cargo test` pass (1338 passed).

r1 findings:
1. changed cells one cycle — fixed: `changed_cells_are_marked_until_the_next_run_goes_out` asserts `[(1,1)]` after a run and empty once the next run is sent; grid tint wired via `GridView.changed` (drawing exempt).
2. read-only — fixed: SELECT refreshes (`a_read_only_profile_refreshes_a_select`), UPDATE refused, gate question (override on) ends the loop with reason and no dialog.
3. busy/closed — fixed: closed connection test; in-flight run test (covers `Status::Running`). The `confirm.is_some()` busy branch stays untested — minor, not a defect.
4. refresh run side effects — fixed for the override (`a_refresh_run_spends_no_override`). History recording skipped for refresh is not asserted — minor residual, not blocking.
5. stop — fixed: `stopping_ends_the_loop`.
6. float path — fixed: `fractional_columns_diff_exactly_and_never_go_negative` (fraction, reset, rate). i64 overflow still untested — minor.
7. NULL numbers — fixed: `null_numbers_stay_null_and_new_keys_count_from_zero`, plus no-number case.
8. `changed_cells` identical / unlike columns / unknown key — fixed.
9. closed/hidden tab — fixed: `a_hidden_tab_loses_its_refresh` (retain on active tab; also covers closed tabs).

No new defects found in the changed tests or the reworked `refresh_step`.

VERDICT: accept

KANBAN-DONE F-06
