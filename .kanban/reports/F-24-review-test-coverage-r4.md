# F-24 review — test-coverage (r4)

Delta since r3: only `merge build` (conflicts in `src/ui/app.rs`, `view.rs`). Kill code and tests are unchanged by the merge.

- `cargo test -q`: all pass (1420 lib tests); the 8 kill-related tests pass on the merged tree.
- Merge resolution in `view.rs`: `grid_links` (kill + `follows_of` wrapper) replaces `follows_of`; the `is_kill_entry` dispatch arm sits before `follow_link`. Both are still exercised by `clicking_kill_in_the_session_menu_asks_about_that_session_in_a_query_tab` and the own-session menu test; foreign-key follow tests still pass.
- No test was dropped or weakened by the merge. No new defects.

No findings.

VERDICT: accept

KANBAN-DONE F-24
