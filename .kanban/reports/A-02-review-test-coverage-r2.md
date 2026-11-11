# A-02 review — test-coverage (round 2)

`cargo test -q` and clippy: clean (live tests ignored, not run).

Round-1 findings:
- `loses_connection` untested — fixed: `only_a_broken_socket_or_answer_loses_the_connection` covers Io/Protocol/Tls (lost) and Conversion/Encoding/Utf16 (kept). `Error::Server` negative case cannot be built outside tiberius; the comment says so and live tests that continue after a failed batch cover it. Acceptable.
- Io branch untested — fixed: `a_closed_socket_drops_the_connection_and_reports_disconnected`.
- plan-off/rollback `!lost` guards unpinned — fixed: `a_lost_read_only_plan_query_sends_no_plan_off_and_no_rollback` (guarded + plan, asserts message has no "plan request"/"rollback"). BEGIN TRANSACTION / plan-on failure paths remain unpinned; they were not reachable by the proxy approach and are out of this round's scope.
- No check for a single Disconnected with nothing after — fixed: `break_and_expect_lost` asserts SILENCE after it and "not connected" on the next run.

No new defects from the fixes.

VERDICT: accept
KANBAN-DONE A-02
