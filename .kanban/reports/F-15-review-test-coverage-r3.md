# F-15 review — test-coverage (r3)

`cargo test -q`: green. Changes since r2 (822067a), both tests only:

- #3 FIXED — `statistics_of_a_tab_off_screen_leave_the_results_view_alone`: new active tab, event for the first tab's query; asserts `app.tab` unchanged, active tab's messages empty, messages land on tab 0. Fails if the `on_screen` check is dropped or messages go to the active tab.
- #8 FIXED — `info_messages_stop_at_the_byte_limit`: exact-fit kept, overflow dropped, later fitting message kept. Catches flipped bound and missing `bytes +=`.
- #7 remains minor, non-blocking.

No new defects.

VERDICT: accept
KANBAN-DONE F-15
