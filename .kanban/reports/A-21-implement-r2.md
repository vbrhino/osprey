# A-21 implement r2

## Changed
- `tests/live.rs`: 3 live tests added for review findings 1, 2, 3, 5:
  - cancel of a read on an already-open reader; reported as exactly "cancelled", no event behind it (main connection kept)
  - stale cancel flag does not cancel the next tree request
  - table-driven: Definition, TableDetails, ScriptSubject, Search, ReadSchema, LoadCatalog, UseDatabase, Health each cancel <1 s on a half-open connection
- `src/db/worker.rs`: unit test for `wait_for`/`cancellable` (flag ends the wait; unset flag returns the answer) — finding 7.
- No production code changed.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green. The 4 new/related live tests pass against 127.0.0.1:14330.

## Open
- Finding 4 (cancel during plan-request/plan-off/rollback drains, `checked` probe cancel): not covered; no cheap deterministic stall point for those.
- Finding 6 (low priority): left.
- 12 live tests still fail on `StatementDone` in `sequence()` (pre-existing, unrelated).

KANBAN-DONE A-21
