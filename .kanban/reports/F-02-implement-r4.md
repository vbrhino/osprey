# F-02 implement r4

## Changed
- Merged `build` into `kanban/F-02` (commit 848b55f).
- `src/diag/mod.rs`: kept F-02's `the_bundled_waits_script_diffs_by_wait_type`; kept build's `the_bundled_scripts_are_listed_for_their_own_engine_only` (Redis/ES lists), with the MSSQL count set to 7 (2 existing + 5 F-02 scripts). Dropped F-02's older SQL-only engine test, which build's test covers.
- `tests/live.rs`: both sides were additions; kept both (F-02 diagnostics live tests and build's catalog-detail tests).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1295 unit tests passed).
`cargo test --test live -- --ignored --test-threads=1` on 127.0.0.1:14330: 75 passed.

## Open
Nothing.

KANBAN-DONE F-02
