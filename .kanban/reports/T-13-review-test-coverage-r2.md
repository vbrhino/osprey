# T-13 review — test-coverage r2

Checked `ff45e2f` (diff `19a1296..HEAD`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` all pass. Live tests not run by this reviewer (no `MSSQL_TEST_*`). The implementer reports 72/72 live passed on 14330, sequentially.

## r1 finding: DONEINPROC/DONEPROC count arms untested — fixed

- `tests/live.rs:3278` `a_procedure_reports_each_count_once` runs `EXEC #bump` and asserts `["count 3", "end"]`.
  - Dropping the `DoneInProc` arm at `vendor/tiberius/src/tds/stream/query.rs:438` gives `["end"]`, so the test fails.
  - A duplicate count for the same statement gives a second `count 3`, so the test fails.
- The `DoneProc` arm is removed. The implementer's probe (`T-13-implement-r2.md`) found that DONEPROC carries no `DONE_COUNT` for either `EXEC` or RPC, so that arm was dead code.
- `surfaces` (`query.rs:454`) matches the same two token kinds as `poll_next`, so `forward_to_metadata` still stops at every item the stream yields.
- No new defect found.

## Findings

None.

VERDICT: accept
KANBAN-DONE T-13
