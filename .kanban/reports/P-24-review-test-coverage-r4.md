# P-24 review — test-coverage, round 4

Scope: `8a0da1e..f80ca81`, checked against the round 3 findings. `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q`: green (592 passed, 4 ignored in the lib target; integration 2 passed, 43 ignored).

## Round 3 findings

| # | Status |
|---|--------|
| 1 `CapacityError` branch only in an ignored test | **fixed**: `a_set_that_grows_past_the_app_limit_fails_the_query_in_its_tab` (not ignored) drives the branch with `append_limit = 4`. It fails if `tab.status = Failed`, `session.status = Failed` or `tabs.finish()` is dropped: the late `Rows`/`QueryDone` asserts catch the missing `finish()`. `append_rows` pre-checks `text_bytes` against `ARENA_LIMIT = u32::MAX`, the same bound `ResultSet::append` checks (`src/model/result.rs:99`), so production behaviour is unchanged. The 4 GiB test is still there as the end-to-end check. |
| 2 closing another tab resets the results area on screen | **fixed**: `ShownTab` is replaced by `Tab::id`. `closing_another_tab_keeps_the_results_area_of_the_tab_on_screen` pins the kept set, cell, widths and `query_sql`. `closing_a_tab_and_adding_one_leaves_the_new_tab_a_fresh_results_area` covers the opposite case. `every_tab_keeps_an_id_no_other_tab_of_its_tabs_ever_had` pins that ids are unique and never reused, both for restored tabs and for the fresh tab left when the last tab is closed. |

## Findings

None. The fixes add no untested behaviour in this facet.

VERDICT: accept

KANBAN-DONE P-24
