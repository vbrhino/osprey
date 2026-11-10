# P-24 review — test-coverage, round 1

Scope: `git diff build...HEAD` (58dd24e). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (568 passed, 4 ignored in the lib target).

## Findings

1. `src/ui/app.rs:431` (`end_running_tab`, called from `Disconnected` and from `send` on a closed channel) — no test. The disconnect tests in panels/gate/connection/catalog never have a query running, and nothing tests "database thread stopped" while a tab runs. If the call is dropped, `tabs.running` keeps the dead query. `query_status` (`view.rs:337`) then shows the tab's frozen `N rows…` and hides `disconnected`/`the database thread stopped`, and that tab still accepts events. Add: run, then `Disconnected` (and a closed command channel), then assert the status line shows `disconnected` and `tabs.running(id)` is `None`.

2. `src/ui/app.rs:402` and `:737` (`set_at` gap fill, plus a chunk with no `ResultStarted` taking the set whole) — coverage lost. The session tests `result_started_creates_the_set_at_its_index` and `rows_at_a_fresh_set_index_bring_their_own_columns` were deleted with the logic and not ported to the app, where the logic now lives. Breaking it is a panic (index into an empty vec) or a garbled grid (`append` against the wrong column count). No app test sends `set_index > 0` at all, so routing to a second set of a tab is untested too. Port both tests to `tests/tabs.rs` through `drain_events`.

3. `tests/tabs.rs:42` `rows_land_in_the_tab_that_ran_them_and_the_status_line_follows_them` — the status-line half catches nothing. The session counts the same rows (`app.rs` Rows arm), so `"3 rows…"` is drawn even if `query_status` ignores the tab and reads `session.status`. AC "the status line shows the running tab's status" therefore has no test that fails when it breaks. Use a case where the tab's status and the session's differ. Example: the tab failed `result too large` while the session keeps counting, or a tab status set directly.

4. `tests/tabs.rs:301` `a_result_too_large_fails_the_query_in_its_tab` is `#[ignore]` — AC "an `append` `CapacityError` fails the query in that tab" is never checked in the default run. Nothing in CI fails if `add_rows` stops failing the tab or stops calling `tabs.finish()`. Add a cheap non-ignored test of the routing: a `CapacityError` seam, or a test-only small capacity. Keep the 4 GiB test as the end-to-end check.

5. `src/ui/app/view.rs:52` `show_tab_results` — untested non-drawing helper. On a tab switch it resets `tab`, `widths`, `cell`, `query_sql` and `plan_error`. No test switches tabs and then exports, opens the cell viewer or reads widths. If it breaks, tab B's grid uses tab A's sampled widths and open cell (wrong cell or out of range), or an `INSERT` export from tab B is named after tab A's query. Add: tab A with a set, cell and `query_sql`; switch to tab B with its own set; assert `cell`/`widths` are empty, `query_sql` is `None` and `tab == Set(0)`.

6. `src/ui/app.rs:746`/`:756` (`set_of`/`slot_index` for `ResultsTab::Pinned`) and `export.rs` — untested pure helpers. Exporting, copying or viewing a cell of a pinned slot has no test. A wrong offset (`index` instead of `sets.len() + index`) would export or show the tab's live set instead of the pinned copy, or share widths/cell with set 0. Add one test: pin set 0, run again with a different set 0, select `Pinned(0)`, copy, assert the pinned rows.

7. `tests/tabs.rs:125` `a_pinned_set_stays_a_result_tab_of_its_tab_through_the_next_run` — asserts `pinned.len() == 1` and a `📌 Result 0` label only. It would not catch the pin button pinning a different set than the one on screen, which is the bug its own comment names. There is only one set. Use two sets with `Set(1)` selected and assert the pinned copy's rows.

8. `src/ui/app/run.rs:124` `explain` refusal while another tab runs — no test. The AC refusal is tested only through `run`. Dropping the new `is_running` branch in `explain` would let a plan request start a second query and steal `tabs.running`. Also untested: `run_error` is cleared by the next run that goes through (`run.rs` `self.run_error = None`). Without that, `another query is running` stays red after a successful run.

9. `src/ui/app.rs:718` and `:492` (tabs store failures) — `open_tabs` (`tabs are not shown`) and `save_tabs` (`tabs are not saved`) have no test. Nor does keeping `saved_tabs` unchanged on failure so the next interval retries. The comment on `the_app_starts_with_the_tabs_the_store_saved` (`tests/tabs.rs:230`) promises "an app with no store still has to leave a buffer", but the test only checks the store-present case. Add the no-store and failing-store cases, or drop the claim from the comment.

10. `src/ui/app.rs:420` `finish_tab` — no test sends `QueryDone`/`QueryFailed` while another tab is on screen and then asserts the running tab's own `status` is `Done`/`Failed` and that `tabs.running` is cleared. `finish_query` is only used with the running tab active, and nothing asserts `tab.status`. A bug that writes the status to the active tab passes every test.

VERDICT: rework

KANBAN-DONE P-24
