# F-02 implement r2

## Changed (test-coverage findings; scripts unchanged)
- `tests/live.rs`:
  - missing indexes: seeds a miss in a scratch database (system DBs record none) and asserts equality, inequality, INCLUDE, the full `create_index` string, `engine_started`, and improvement ordering.
  - waits: proves WAITFOR is in the counters first, asserts non-empty and `wait_ms` DESC.
  - locks: asserts `locks` grouping (3 row locks -> one group), `is_me`, WAIT row first with the object name.
  - open transactions: asserts `started`, `age_s`, `last_statement`, `is_me` = 1 for the own session, and the per-database second result set.
  - index usage: unique-index exemption, PK exemption, untouched heap with no stats row.
  - `column_names` no longer panics on empty results.
- `src/diag/mod.rs`: unit test that the bundled Waits script has `delta_key == wait_type`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.
Live on 14330: the five script tests pass (run twice).

## Open
- Not done: the architecture note that `last_read` ignores `last_user_lookup` (cosmetic, not in the criteria).

KANBAN-DONE F-02
