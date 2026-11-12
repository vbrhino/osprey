# F-02 review — test-coverage (r4)

Checked: HEAD `848b55f` (merge of `build` into the F-02 branch). The F-02 scripts under `diagnostics/mssql/` are unchanged since r3. The five live tests in `tests/live.rs` (locks, open transactions, waits, missing indexes, index usage) are intact. The merge removed one line from `tests/live.rs`, which is not from the F-02 tests.

`src/diag/mod.rs`: the merge keeps `the_bundled_waits_script_diffs_by_wait_type` (delta-key). The MSSQL count of 7 is asserted in `the_bundled_scripts_are_listed_for_their_own_engine_only`, so the engine-isolation guard still covers the F-02 scripts.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` are green. The live tests are ignored without the database.

## Findings
None.

VERDICT: accept

KANBAN-DONE F-02
