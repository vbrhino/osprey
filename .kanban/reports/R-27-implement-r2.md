# R-27 implement r2

## Changed (test-coverage findings)
- `src/ui/index_tree.rs`: replaced the a11y test with `hovering_a_row_shows_the_full_name` (pointer hover at fixed frame times, tooltip text is the bare name; fails when `on_hover_text` is removed — mutation-checked).
- `src/es/worker.rs`: list test now has two indices, asserts the exact `_cat/count/<index>` request lines (one per listed index, none for dot names); new `list_indices_keeps_the_lucene_count_when_the_count_fails` (500 on count keeps `docs.count`).
- `src/ui/editor.rs`: Explain test loops Elastic, Redis, Mssql against `kind.caps().explain` (covers switching back to SQL Server).
- `src/ui/app/tests/es.rs`: bar test now asserts the default index is drawn in weak text.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (972 passed).
- UAT suite (`cargo test --test uat -- --ignored --test-threads=1`, local ports): 8 passed.

## Open
- Not added: bar test for empty default index and for Redis (no production change; the branch is covered by `caps().databases`).

KANBAN-DONE R-27
