# T-13 review — test-coverage r1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` green (1265 unit passed; live tests ignored without `MSSQL_TEST_*`, not run by this reviewer).

Covered:
- AC1 order (`info hello`, `metadata`, `row 1`, `count 1`, `count 3`, `end`): catches a dropped INFO, a dropped DONE count, reordering, and a count emitted without `DONE_COUNT` (the PRINT's and the batch-final DONE would show up as extra `count 0`).
- AC2 (`error first`, `error second`, `failed first`): catches keeping only the first error, and a changed final `Err`.
- `forward_to_metadata` stopping at messages (error-only batch → `simple_query` returns `Ok`): exercised end to end by the existing `an_error_in_the_second_batch_fails_the_query_and_stops_the_rest` (batch 2 fails before any token surfaces) and by `stream_items` itself.
- `collect_results` ignoring the new items: exercised by the catalog/health live paths (`into_first_result` on SELECTs that now carry a `RowCount`).

## Findings

- `vendor/tiberius/src/tds/stream/query.rs:438-443` — the `DoneInProc` and `DoneProc` arms of `RowCount` have no test: delete either arm and every test stays green. Both live tests run plain batches, which only send DONE. Why it matters: "Done* row counts" is in scope, and statements inside a procedure, `EXEC`, or `sp_executesql` (`client.query` with params) report their counts only through DONEINPROC/DONEPROC. Including DONEPROC can also produce a duplicate count for `EXEC proc` (DONEINPROC + DONEPROC); the implementer lists that as unchecked (`T-13-implement-r1.md`, Open). Add one live `stream_items` case, e.g. setup `CREATE PROCEDURE #bump AS UPDATE #counted SET n = n + 1;`, batch `EXEC #bump;`, and assert the exact item list. That pins the in-proc count and settles the double-count question before A-13 renders "n rows affected".

VERDICT: rework
KANBAN-DONE T-13
