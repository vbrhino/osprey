# A-21 implement r3

## Changed
- `tests/live.rs` only (no production code):
  - `half_open_proxy` takes `stall_on`: stalls itself when a client packet ends in that batch's UTF-16 text; `behind_proxy_stalling_on`, `cancel_once_stalled`, `assert_cancelled_at_once` helpers.
  - 4 live tests for review finding 4:
    - `a_cancel_reaches_the_plan_request` (SHOWPLAN_XML ON drain)
    - `a_cancel_reaches_the_plan_request_being_turned_off` (STATISTICS XML OFF drain)
    - `a_cancel_reaches_the_rollback_of_the_backstop_transaction` (ROLLBACK drain)
    - `a_cancel_reaches_the_probe_after_a_failed_read` (`checked` Cancelled arm, via LoadCatalog of a missing database)
  - Each asserts exactly "cancelled" (probe: "...; cancelled", no LOST), no Plan event, < 1 s.

## Mutation check
Each `cancelled = true` arm replaced by a no-op, live tests rerun:
- plan-off arm, rollback arm, `checked` Cancelled arm: caught.
- plan-request arm: equivalent mutant — the still-set flag makes the first batch wait return Cancelled, same outcome. The test still fails if that drain ignores the flag.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.
Live `a_cancel_reaches*` (5 tests) against 127.0.0.1:14330: all pass.

## Open
- Finding 6 (low priority): left.
- Pre-existing `StatementDone` failures in `sequence()` live tests (e.g. `cancelling_a_plan_reopens_the_connection_it_cancelled`, `a_cancel_keeps_the_rows_the_query_already_sent`): unrelated, unchanged.

KANBAN-DONE A-21
