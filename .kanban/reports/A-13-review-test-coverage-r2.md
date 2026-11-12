# A-13 review r2 — test-coverage

`cargo test -q` passes (1360 unit tests, 0 failed).

r1 findings:

- `messages.clear()` on a new run — fixed. `src/ui/tabs.rs` start test now pushes a message and asserts it is gone.
- `QueryFailed` fallback — fixed. `a_failure_without_a_batch_error_is_listed_in_messages` asserts `[Error("connection reset")]`.
- Stale event — fixed. `a_message_of_a_replaced_query_is_dropped` sends `Info` with a non-running `query_id` and asserts the tab stays empty.
- Messages slot gate — fixed. `the_messages_slot_shows_only_with_messages` checks absent and present via `result_slots`, which is now `pub(super)`.
- Rows-affected formatter, live error count — optional in r1, not raised again.

No new defect from the fixes.

VERDICT: accept

KANBAN-DONE A-13
