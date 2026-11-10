# P-24 review — architecture, round 3

Checked commit `8a0da1e` against the round 2 findings. `cargo fmt --check`, clippy (`-D warnings`) and `cargo test` all pass (588 passed). Scope is unchanged: `app.rs`, its `app/` submodules and tests.

## Round 2 findings

- **Rename reset the results area: fixed.** The app now recognises the tab on screen by its address and the number of tabs (`ShownTab`, `app.rs:735`), no longer by its title. The new test `renaming_the_tab_on_screen_keeps_its_results_area` covers it. Closing the tab on screen is still detected even when another tab has the same title; the new test `closing_a_tab_under_another_of_the_same_title_gives_the_survivor_its_own_results` covers that.
- **Running row count (non-blocking note): addressed.** The app now counts by the reducer's own rule (latest query, still running), reading the count before the chunk moves into the tab (`app.rs:296-301`). There is no copy, and the rule matches `Session::accepts`.

## New, non-blocking

- `src/ui/app/view.rs:55` — `show_tab_results` calls `self.tabs.saved().len()` every frame. `saved()` clones the title and SQL of every tab, so each frame allocates in proportion to all open buffers just to read a count. Round 1 suggested this check, so it does not block. A tab count from `Tabs` would avoid the copy, but `Tabs`' API is fixed and has none.
- Because the tab count is now part of the identity, closing *another* tab also resets the results area of the tab on screen: it returns to `Result 1`, closes the cell viewer, and clears `query_sql` until the next run. Closing a tab before the one on screen already did this in round 1, because the address moved. This is a side effect of a change to the tab strip, not of a label change, so it does not block.

VERDICT: accept
KANBAN-DONE P-24
