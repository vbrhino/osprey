# F-03 implement r1

## Changed
- `diagnostics/mssql/`: top-queries-cpu, top-queries-reads, database-properties, query-store-top, query-store-regressed, agent-jobs, deadlocks (`.sql`)
- `src/diag/mod.rs`: seven scripts registered in `BUNDLED`; unit-test title list and count updated (14)
- `tests/live.rs`: two live tests (columns of all seven via read-only worker; Query Store off gives one status row)

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1298 unit tests).
Live on 14330: both new tests pass.

## Open
- Gate allows no IF/TRY/dynamic SQL, so msdb unreadable fails the whole script (permission hint via `needs`); `n/a` only when no backup row exists.
- Query Store off: a `status` column carries "Query Store is off in <db>" in one row.
- `src/diag/mod.rs` is outside the stated boundary but registration requires it.

KANBAN-DONE F-03
