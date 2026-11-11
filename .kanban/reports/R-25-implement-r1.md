# R-25 implement r1

## Changed
- `src/db/worker.rs`: pure `sql_type_name(ColumnType) -> &'static str` (all tiberius 0.13 variants); `columns_of` uses it; table test `every_driver_type_names_a_sql_type_the_value_kind_knows` (names + non-Other `value_kind` except udt/null/sql_variant/*binary/image/uniqueidentifier).
- `tests/live.rs`: `one` column asserts `type_name == "int"` (comment: filters and sort key on it); unused `ColumnType` import removed.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (904 passed).
- Live: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 ... cargo test --test live -- --ignored --test-threads=1`: 43 passed.

## Open
- None.

KANBAN-DONE R-25
