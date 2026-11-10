# P-24 review — test-coverage, round 3

Scope: `0e6a8dc..8a0da1e`, checked against the round 2 findings. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (588 passed, 4 ignored in the lib target).

## Round 2 findings

| # | Status |
|---|--------|
| 1 CapacityError only in an ignored test | **not fixed**: `tests/tabs.rs:993` is still the only check and still `#[ignore]` |
| 2 session row count untested | fixed: `the_status_line_falls_back_to_the_session…` now streams real `Rows` after the close and expects `7 rows…`. It fails if the arm stops counting, or counts only what the tab took. |
| 3 same-title tabs | fixed: `ShownTab` is now address + tab count. `closing_a_tab_under_another_of_the_same_title…` covers the collision, and `renaming_the_tab_on_screen_keeps_its_results_area` pins the rename case. |

## Findings

1. `src/ui/app.rs:405-412` / `tests/tabs.rs:993` — open since round 1 (#4). The AC "an `append` `CapacityError` fails the query in that tab (`result too large`)" has no test in the default run. Removing `tab.status = Failed(..)`, `session.status = Failed(..)` or `self.tabs.finish()` from that branch fails nothing in `cargo test`. Add one non-ignored test that reaches the branch cheaply, e.g. a `#[cfg(test)]` capacity limit on `ResultSet` or a seam around `append`. Keep the 4 GiB test as the end-to-end check.

2. `src/ui/app/view.rs:52-57` (`ShownTab { address, tabs }`) — new code from the fix, and the change it causes is untested. Closing a tab to the right of the tab on screen keeps the screen tab's address but changes the tab count. The tab on screen therefore loses its own results area: `tab` jumps to `Set(0)`, the open cell and sampled widths go, and `query_sql` becomes `None`. The effect is the same kind as the rename reset that round 3 removed, but this one comes from closing another tab. No test closes a tab other than the one on screen. Decide whether that reset is intended. Pin it with a test either way: assert the results area is kept, or assert the reset if it is deliberate. Non-blocking alone.

VERDICT: rework

KANBAN-DONE P-24
