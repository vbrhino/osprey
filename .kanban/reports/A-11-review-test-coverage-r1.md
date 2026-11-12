# A-11 review — test-coverage (r1)

Checked: `git diff build...HEAD`. Unit test `the_chip_follows_the_last_set_of_each_option` and the two live tests read well; the criteria's happy paths are covered. Gaps:

- src/ui/link.rs:~290 (tests) — `SessionSet::apply` edge cases untested: `SHOWPLAN_ALL` / `SHOWPLAN_TEXT`, `SET ROWCOUNT 0` mixed with other statements in one batch, tokenize error leaves state unchanged, `SET ROWCOUNT @n` (variable, no Number token → chip stays stale), `SET` inside a comment or string. Any of these can show a chip that lies; the one test covers only the straight path.
- src/ui/app/run.rs:334 — the wiring `link.session_set.apply(&sql)` on run has no test. Deleting the call fails nothing, so the chip would never show and no test would notice. Needs an app-level test (run `SET ROWCOUNT 2` → `active_link().session_set.chip()` is `Some`), in the style of src/ui/app/tests.
- src/ui/app/view.rs:712 — chip drawing is `show*`-exempt, but nothing pins that the chip is per active link (second link without SET shows none); covered only if the run.rs test above also checks a second link.
- src/db/worker.rs:337-345 — the reader's `USE <db>` tracking (reader follows `connection.context`) has no test. A regression where the reader stays in the first database would make the catalog/definition/children reads show the wrong database after the user switches; no live test switches database and then explores.
- src/db/worker.rs:~357 `forget_failed_reader` — the reset-on-failure path (next read opens a fresh reader) has no test; a broken reader after a failed read would fail all later explorer reads.
- tests/live.rs — completion `Catalog` and `Health` reads were moved to the reader too (scope: "explorer, catalog, completion, health") but only the explorer is tested under `SET ROWCOUNT`/`SHOWPLAN_XML`. A regression back to `connection.client` for `Command::Catalog` / `Command::Health` / `Definition` passes all tests. Add live tests: catalog object count under `SET ROWCOUNT 2`; health ok under `SET SHOWPLAN_XML ON`. (Catalog under ROWCOUNT is the most likely silent one.)
- tests/live.rs showplan test — does not assert the SET reached the main session (comment says it "must still reach the server"); e.g. a follow-up `select` on the main connection returning a plan rather than rows. Without it, a regression swallowing the SET passes.
- TEXTSIZE (scope line) — no test that a `SET TEXTSIZE` on the session leaves a long definition/catalog read untruncated.
- Cancel/reopen (worker.rs:688-705) resets server session options but `session_set` is not cleared: chip stays after a cancel-reopen. Neither behaviour nor a test exists; at minimum a test fixes the intended behaviour.

VERDICT: rework
KANBAN-DONE A-11
