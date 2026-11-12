# F-02 implement r1

## Changed
- `diagnostics/mssql/{locks,open-transactions,waits,missing-indexes,index-usage}.sql` (new)
- `src/diag/mod.rs`: five scripts added to `BUNDLED`; existing tests use a `BUNDLED_TITLES` list
- `src/ui/app/tests/diag.rs`: user-script example renamed Locks -> Mine (Locks is bundled now)
- `tests/live.rs`: one live test per script

## Notes
- Open transactions returns two result sets: transactions, then `log_reuse_wait_desc` per database.
- Locks resolves object/index names for the connection's current database only.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.
Live (14330): the five new tests pass.

KANBAN-DONE F-02
