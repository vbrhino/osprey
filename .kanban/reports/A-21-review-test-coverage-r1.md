# A-21 review — test-coverage r1

Ran `cargo test -q --lib`: 1425 pass. The three live tests are `#[ignore]` (need MSSQL_TEST_*); not run here.

## Findings

1. tests/live.rs:4313 (`a_tree_request_can_be_cancelled`) — asserts only the `ExploreFailed "cancelled"` event and the time. The stall is set before the first explore, so the cancel hits the *first-use reader connect* (`reader()`), not a wait on an open reader. A bug where `read()`/`cancellable` covers only the connect, but the catalog query waits (`catalog::children` over an already-open reader) ignore the flag, would pass. Add a variant: explore once healthy (reader open), stall, explore again, cancel.
2. tests/live.rs:4313 — no assertion that the main connection survives a cancelled tree request (the new `checked` early return on `CANCELLED`, "says nothing of the main connection"). Missing: after the cancel, a follow-up query/explore on the stalled-then-unstalled path, or at least that no `Disconnected`/lost event follows. Mutating `checked` to drop the early return (marking the connection lost on a cancelled read) is uncaught on a healthy connection; on the stalled proxy it is masked.
3. src/db/worker.rs:424 — `uplink.cancel.store(false)` at the top of `handle` (stale flag must not cancel the next command) has no test. Removing it breaks nothing in the suite; a flag left set by a finished command would cancel the next tree request/query immediately. Needs a live test: cancel after the command ended (or before), then run a command and expect success.
4. src/db/worker.rs:313-321 — the new `checked` branch `Err(QueryError::Cancelled) => slot.lose(...)` with `"…; cancelled"` (cancel during the ALIVE_QUERY probe) is untested. Same for `execute` branches: cancel during the plan-request `drain`, the plan-off `drain` and the `ROLLBACK_TRANSACTION` drain (each sets `cancelled = true`). Only the BEGIN path is covered (read-only test). A wrong flag (e.g. plan-off cancel leaving `cancelled` false) is uncaught.
5. Coverage of "every await on the SQL client goes through the cancellable wait": only `Explore` is exercised. `Definition`, `TableDetails`, `ScriptSubject`, `Search`, `Schema`, `Catalog`, `Health`, `UseDatabase` (`use_database`/`report_context`/`context`) and `revive`/`reopen(cancel)` each got a changed call but no test. A table-driven live test over these commands behind the half-open proxy would catch a missed `read()` wrapper or an un-passed `cancel`.
6. tests/live.rs:4271 vs 4290 — `a_cancel_on_a_half_open_connection…` and `a_cancel_reaches_the_backstop…` are identical except `read_only`; the first stalls at the first batch drain, the second at BEGIN. Both are fine as distinct paths, but the first is not asserting what its comment claims (reopen not blocking the report): it only checks the event order/time and does not check that the worker is usable or that `Disconnected` follows without hanging past the connect timeout. Weak but acceptable; low priority.
7. src/db/worker.rs unit test `a_set_cancel_flag_ends_a_wait_on_work_that_never_finishes` — covers `cancellable` only. `wait_for` (the path every `drain` uses, including its `Ok(Ok(_)) if cancel` branch that discards a finished answer) has no unit test, and neither has the "unset flag lets finished work through" case for `cancellable` (a mutation that always returns `None` passes). Both are cheap pure-tokio unit tests.

## Verdict

Acceptance criteria are each named by a live test (1 s cancel; tree cancel), so no criterion is wholly missing, but the tree test misses the main bug class (finding 1) and the stale-flag reset (3) is unguarded.

VERDICT: rework
KANBAN-DONE A-21
