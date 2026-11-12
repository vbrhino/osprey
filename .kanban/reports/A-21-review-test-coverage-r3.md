# A-21 review — test-coverage r3

Delta judged: df0b0f3 (live tests are `#[ignore]`, not run here).

## r2 finding

4. Fixed — the proxy now stalls on a given client batch (UTF-16LE suffix match against the worker's own constants: `SET SHOWPLAN_XML ON`, `SET STATISTICS XML OFF`, `IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION`, `SELECT 1`). New tests:
   - `a_cancel_reaches_the_plan_request`
   - `a_cancel_reaches_the_plan_request_being_turned_off`
   - `a_cancel_reaches_the_rollback_of_the_backstop_transaction`
   - `a_cancel_reaches_the_probe_after_a_failed_read` — asserts `; cancelled` suffix and no LOST text.
   All but the probe test assert exactly `"cancelled"`, no `Plan` event, < 1 s. A missing `cancelled = true` in any of these arms would fail them.

## New defects from the fix

None found. `cancel_once_stalled` waits for the proxy to see the batch (bounded by a deadline), so the tests are not timing guesses.

VERDICT: accept
KANBAN-DONE A-21
