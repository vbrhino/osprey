# F-03 implement r2

## Changed
- `diagnostics/mssql/top-queries-{cpu,reads}.sql`: statement text, handle and offsets now come from one row per `query_hash` (ROW_NUMBER), sums via window aggregates.
- `diagnostics/mssql/query-store-{top,regressed}.sql`: divisions guarded with `NULLIF` (the new Query Store-on test found a divide-by-zero in the regressed script).
- `src/diag/mod.rs`: unit test that both top-queries scripts carry `delta-key: query_hash`.
- `tests/live.rs`:
  - column test lists every card column and collects all failures instead of stopping at the first;
  - new: `n/a` backup columns for tempdb; ranking by own measure and unique `query_hash`; Query Store ON in a scratch database (no "off" row, top lists the marker statement); every Deadlocks row holds a `<deadlock` report;
  - the `USE master` result is now asserted.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.
Live on 14330: all F-03 live tests pass.

## Open
- msdb unreadable still fails the whole database-properties script (no TRY/dynamic SQL under the gate); `n/a` only for missing backup rows.
- Regressed ratio / 1h-vs-7d split is not asserted with seeded history (needs hours of Query Store data).

KANBAN-DONE F-03
