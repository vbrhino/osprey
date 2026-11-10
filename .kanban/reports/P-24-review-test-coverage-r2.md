# P-24 review — test-coverage, round 2

Scope: `58dd24e..0e6a8dc`, checked against the round 1 findings. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (586 passed, 4 ignored in the lib target).

## Round 1 findings

| # | Status |
|---|--------|
| 1 end_running_tab | fixed: `disconnecting_ends_the_query_in_the_tab_that_ran_it`, `a_stopped_database_thread_ends_the_query_in_flight` |
| 2 gaps / own columns | fixed: `a_set_announced_past_…`, `a_chunk_that_arrived_without_…`; `set_index 1` covered by `pinning_keeps_the_set_on_screen…` |
| 3 status line tab vs session | fixed: session forced to 99; plus `the_status_line_falls_back_to_the_session…` |
| 4 CapacityError only in an ignored test | **not fixed**, see below |
| 5 show_tab_results | fixed: `switching_tabs_retires_…`, `closing_the_tab_on_screen_gives_…` |
| 6 Pinned slot helpers | fixed: `copying_from_a_pinned_result_tab…`, `the_viewer_of_a_pinned_result_tab…` |
| 7 pin the set on screen | fixed: `pinning_keeps_the_set_on_screen_and_not_the_first_of_the_tab` |
| 8 explain refusal / run_error cleared | fixed: three tests, including the gate path |
| 9 tabs store failures, no store | fixed: three tests; comment corrected |
| 10 finish_tab off screen | fixed: done and failed variants |

## Findings

1. `src/ui/app.rs:402` / `tests/tabs.rs:845` — round 1 #4 is unfixed. The only test of the AC "an `append` `CapacityError` fails the query in that tab (`result too large`)" is still `#[ignore]`. The default run never checks it, so dropping the `tab.status = Failed`, the `session.status = Failed` or the `tabs.finish()` in that branch fails no test. Add a cheap non-ignored check: a test-only capacity seam on `ResultSet::append`, or a factored `fn fail_too_large(&mut self, …)` driven directly.

2. `src/ui/app.rs:292-295` — new code from the fix has no test. The Rows arm now adds `add_rows`' return to `session.status` itself, instead of `Session::apply`. Every app test that reads the session count sets it by hand (`tabs.rs:72`, `:104`). If the arm stops adding, or adds the chunk size where the tab dropped the rows (closed tab: `add_rows` returns 0), no test fails. The count shows exactly when no tab runs the query, as in `the_status_line_falls_back_to_the_session…`. Drive that test with real `Rows` after the close and assert the session count, instead of writing `Running { rows: 99 }`.

3. `src/ui/app.rs:731` `ShownTab` (address + title) and `view.rs:102`/`:330` widths column-count guard — new code from the fix. Tests cover only tabs with different titles (`Query 1` vs `Query 2`). Two tabs can share a title: two `Definition` answers for one object both get `orders`, and rename is free. Closing one moves the other into the same address with the same title, so `show_tab_results` keeps the old `tab`, `cell` and `query_sql`. The new `fits` guard in `ensure_widths` and the matching guard in `show_slot` exist for exactly this case, and nothing exercises them. Removing either guard passes every test. Add a closing test with two same-titled tabs and different column counts. Assert the survivor's widths match its columns and `query_sql` is not the closed tab's. If `query_sql`/`cell` do survive, that is a defect in the fix, not only a missing test.

VERDICT: rework

KANBAN-DONE P-24
