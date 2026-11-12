# F-02 implement r3

## Changed
- No file changes. The r1 reviews (architecture, code-guidelines) and the r2 test-coverage review all end `accept`. The code-guidelines nits were already resolved by r2: `tests/live.rs` has no `if let Some(row) = rows.first()` guard and no over-wide comment in the diagnostics tests.
- Working tree clean after `cargo fmt`; nothing to commit (HEAD `4c269c5`).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1090 unit tests passed, integration suites passed, live tests ignored).
Live tests on 14330 were not re-run in r3; they passed in r2.

## Open
- Cosmetic: `index-usage.sql` `last_read` ignores `last_user_lookup` (not in the criteria).
- `hold_row_lock` in `tests/live.rs` creates its table only if absent, so a leftover table from an aborted run breaks the `locks = 3` assertion until it is dropped.

KANBAN-DONE F-02
