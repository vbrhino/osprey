# N-08 review — test-coverage, round 2

Scope: `git diff build...HEAD`, with `c37685c` holding the round-1 fixes. I ran `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q`; all three pass. The unit tests give 147 passed, 2 ignored. In `tests/live.rs` all 18 tests are ignored: there is still no server, so no live test has run.

Round-1 findings, rechecked:

1. `@@TRANCOUNT` test: fixed. Both later queries now expect `1`. If the previous rollback were missing, the second one would read `2`, so the test catches it.
2. Rollback after a failed batch: fixed by `the_rollback_runs_after_a_batch_that_failed`. `CAST('x' AS int)` gets past the gate. The conversion error aborts the batch but, with `XACT_ABORT` off, leaves the transaction open, so a skipped rollback shows up as `@@TRANCOUNT` = 2.
3. Refused write that the rollback hid: fixed. The witness is now `SET LOCK_TIMEOUT 5000` in a second `GO` batch. The gate allows that batch on its own, and a rollback does not undo a session `SET`. If the gate were removed, or checked only per batch, `@@LOCK_TIMEOUT` would read `5000`.
4. Quoting in `UseDatabase`: fixed. If the name `tempdb; SELECT 1 --` were not quoted, `USE` would succeed and move the connection to `tempdb`. The test would catch that twice: there would be no `UseFailed`, and `DB_NAME()` would change.
5. Hard-coded `master`: fixed. The test reads the database before the failed `USE` and compares afterwards.

No new findings. The combined message for a failing rollback (`worker.rs:363-366`) has no test. That stays acceptable: no script the gate allows can force the rollback to fail, and the worker has no seam for faking the client.

The live tests still need a run against a server before merge. That is an open process step, not a coverage gap.

VERDICT: accept

KANBAN-DONE N-08
