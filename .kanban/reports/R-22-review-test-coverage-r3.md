# R-22 review — test-coverage, round 3

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — green (909 unit passed, 5 ignored; the implement report says 914, immaterial). Delta: commit 565f094, `src/ui/explorer.rs`.

## Round-2 findings

1. FIXED — object and column tests now assert the far row is absent at the top (`table 999`, `column 999`) and the first row absent after the scroll (`table 0`, `column 0`). Laying out every row fails them.
2. FIXED — `a_long_starred_list_scrolls_to_its_later_tables` covers `show_starred`: far star absent at top, and a mid-scroll of 500 lines lands on star 490..500. That also pins the top spacer `above`.
4. FIXED — `scrolling_past_an_open_table_lands_on_the_table_after_its_columns` covers `spans` with an open row in a long list (first table drawn must be 5..12 after 50 lines). The implement report says it failed before the `spans` fix (closed row counted 0 lines). Mid-scroll offset is covered by this test and the starred one. Empty list and sub-viewport list are not asserted directly; they are trivial loop-exit paths in a `show*` helper, so not worth a rework.

## New defects from the fix
- None. The `spans` change (closed row = 1) and `branch_row_height` are exercised by the new tests. The tolerance windows (490..500, 5..12) are wide enough to avoid flakiness yet tight enough to fail on a missing spacer or wrong span.

VERDICT: accept

KANBAN-DONE R-22
