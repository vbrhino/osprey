# A-05 review — test-coverage (r1)

`cargo test -q` passes (live/UAT tests are `#[ignore]`, not run here).

Findings:
- src/db/worker.rs:1321 — the unit test calls `check_estimated_script` directly with no connection, so it never exercises the changed branch in `query` (`!plans.runs()` now ignores `guarded`). Reverting to `if !guarded { None }` leaves it green. Only the ignored live test (tests/live.rs:1655) catches that. `query` needs an open slot, so a unit test is hard; the live test is the right guard. Low severity, no action beyond keeping it.
- tests/live.rs:1655 — covers the criterion on writable and read-only, with the message and a follow-up check that the script did not run. It uses `SELECT 1 INTO #planned` rather than the criterion's `SELECT @@SPID`. Equivalent, and a stronger "nothing ran" check.
- tests/uat/sql.rs:176 — covers the prod-profile refusal (the UAT criterion). It skips silently when `demo_profile` returns None, as the neighbouring UAT tests do.
- No regression test pins that an actual (`plans.runs()`) plan on an unguarded connection stays ungated. Not in the card's criteria; no finding.

No defect in this facet.

VERDICT: accept

KANBAN-DONE A-05
