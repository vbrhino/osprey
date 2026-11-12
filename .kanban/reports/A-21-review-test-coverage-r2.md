# A-21 review — test-coverage r2

Delta judged: 53c6812. `cargo test -q --lib` not rerun for live tests (ignored, need MSSQL_TEST_*).

## r1 findings

1. Fixed — `a_tree_request_on_an_open_reader_can_be_cancelled_without_losing_the_connection` explores healthy first (reader open), then stalls and cancels.
2. Fixed — same test asserts message is exactly `"cancelled"` (dropping the `checked` early return would append `; cancelled`) and `assert_silent` (no Disconnected/lost event).
3. Fixed — `a_stale_cancel_flag_does_not_cancel_the_next_tree_request`; fails if the reset in `handle` is removed.
5. Fixed — `every_command_that_waits_on_the_server_can_be_cancelled` covers Definition, TableDetails, ScriptSubject, Search, ReadSchema, LoadCatalog, UseDatabase, Health, each on a fresh stalled worker, message `"cancelled"` and < 1 s.
6. Not required (low priority in r1).
7. Fixed — `a_wait_ends_on_the_flag_and_otherwise_returns_the_answer` covers `cancellable` and `wait_for` with flag unset and set.

## Not fixed

4. src/db/worker.rs (`checked` Cancelled arm; `execute` cancel arms for the plan-request drain, plan-off drain, and ROLLBACK drain) — still no test. Only the BEGIN arm (read-only test) and the batch arm are covered. A wrong flag in any of these arms (e.g. `cancelled` left false after a plan-off cancel, so the query reports success or a lost connection) passes the suite. No new defect introduced by the fix.

VERDICT: rework
KANBAN-DONE A-21
