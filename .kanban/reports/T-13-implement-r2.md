# T-13 implement r2

Finding (test-coverage r1): DONEINPROC / DONEPROC count arms untested; possible double count for `EXEC proc`.

## Probe (127.0.0.1:14330, throwaway test, deleted)
- `EXEC #proc` (simple_query): one DONEINPROC with count 3; DONEPROC carries no `DONE_COUNT`.
- RPC `client.query("UPDATE … WHERE n > @P1")`: count 3 once; `EXEC #proc; SELECT @P1` over RPC: `RowCount(3)`, metadata, row, `RowCount(1)` — no duplicates.
- So DONEPROC never yields a count; its arm was dead and untestable.

## Changed (commit `ff45e2f`)
- `vendor/tiberius/src/tds/stream/query.rs`: `RowCount` and `surfaces` match only `Done` and `DoneInProc`; DONEPROC arm removed. Patched lines formatted with rustfmt (vendor files only touched where patched).
- `vendor/tiberius/src/lib.rs`: crate doc names DONE and DONEINPROC.
- `tests/live.rs`: `a_procedure_reports_each_count_once` — setup creates `#counted` and `#bump` (via `EXEC('CREATE PROCEDURE …')`), batch `EXEC #bump;`, asserts `["count 3", "end"]`. Fails if the DONEINPROC arm is dropped (`["end"]`) or a DONEPROC count is added back on a server that sends one (`count 3` twice).
- `.kanban/architecture.md`: Libraries row says DONE/DONEINPROC, once per statement, also inside a procedure.

## Vendor diff vs pristine (`git diff --stat b265dee HEAD -- vendor/tiberius`)
```
 vendor/tiberius/src/lib.rs                        |  9 ++++-
 vendor/tiberius/src/tds/codec/token/token_done.rs |  7 ++++
 vendor/tiberius/src/tds/codec/token/token_info.rs | 42 +++++++++++++++++++---
 vendor/tiberius/src/tds/stream/query.rs           | 43 ++++++++++++++++++-----
 vendor/tiberius/src/tds/stream/token.rs           |  3 --
 5 files changed, 87 insertions(+), 17 deletions(-)
```

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (10 test binaries, 0 failed).
- Live: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored --test-threads=1` → 72 passed, 0 failed.

## Open
- Parallel live runs still flake in DB-count / session-rowcount / showplan tests; pre-existing (same on `6ce38b0`, see r1).

KANBAN-DONE T-13
