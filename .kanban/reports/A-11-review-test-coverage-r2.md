# A-11 review — test-coverage (r2)

Checked commit 687d7aa against the r1 findings. `cargo test -q` passes (1077 + others), clippy clean.

r1 findings:
- apply edge cases (SHOWPLAN_TEXT/ALL, comment/string, tokenize error, reset inside script) — fixed: `every_showplan_flavour_shows`, `a_set_that_did_not_run_leaves_the_chip_alone`, `a_rowcount_reset_inside_a_longer_script_clears_the_chip`. (`SET ROWCOUNT @n` left untested; it is ignored, no chip lie that a limit-free default would not already give — taste, not a defect.)
- run.rs wiring — fixed: `a_run_that_sets_rowcount_shows_the_chip_until_the_connection_is_reopened` fails if `apply` is not called.
- per-link chip (view.rs) — drawing is exempt; state is per `Link`, pinned through `link(&app)`. Accepted.
- reader USE tracking — fixed: `health_follows_the_database_under_a_session_rowcount` switches master/user DB and compares figures.
- catalog/definition/health on reader — fixed: `catalog_and_definition_are_whole_under_session_rowcount_and_textsize`, and the health test above.
- SET reaches main session — fixed: `a_showplan_set_stays_on_the_main_session_after_the_explorer_read`.
- TEXTSIZE — fixed: covered in the catalog/definition live test.
- cancel/reopen clears chip — fixed: `a_cancelled_run_clears_the_chip`, plus reconnect clear in the first test.
- `forget_failed_reader` reset path — still untested; it is a three-line guard that needs a server-side connection kill to exercise. Not a defect of the criteria; noted only.

No new defect found in the added tests.

VERDICT: accept
KANBAN-DONE A-11
