# V-03 implement r1

## Changed
- `src/sql/count.rs` (new): `count_query(sql) -> Option<String>` + 5 tests.
- `src/sql/mod.rs`, `src/db/mod.rs`: register modules.
- `src/db/count.rs` (new): `spawn(cfg, query, notify) -> Receiver<Result<u64,String>>`; one-shot thread + connection, read-only backstop.
- `src/db/worker.rs`: `connect`, `ConnectError`, `CONNECT_TIMEOUT` made `pub(super)`.
- `src/ui/app/paused.rs`: Load all counts first (`Counting` -> `About N rows (M more). Load all?`, else `The total is unknown. Load all?`); count goes through the run gate; No drops the count, pause stays.
- `src/ui/app.rs`: injectable `count_rows` field.
- `src/ui/app/tests/paused.rs`: counted question, uncountable script, No keeps the pause.
- `tests/live.rs`: count on its own connection of a paused 50 000-row run (49 000 more; stream untouched; Load all finishes).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.
Live `the_count_of_a_paused_run_runs_on_its_own_connection` on 127.0.0.1:14330: pass.

## Open
- Derived-table limits (duplicate or unnamed columns, e.g. `SELECT 1`) make the server refuse the count; the bar then falls back to "The total is unknown".

KANBAN-DONE V-03
