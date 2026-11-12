# F-07 implement r1

## Changed
- `src/model/plan.rs`: `MissingIndex` (impact, table, equality/inequality/include) with `ddl()`; `Plan.missing_indexes`; parser for `MissingIndexGroup`/`ColumnGroup @Usage`; fixture test.
- `src/ui/plan_view.rs`: banner per hint (impact + monospace `CREATE INDEX` + Copy button via `copy_text`, never executes); two tests (listing/none, copy).
- `src/ui/tabs.rs`: test fixture `Plan` got the new field (compile fix, outside listed boundaries).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1098 passed).

## Open
- architecture.md gave no explicit signatures for this card; `MissingIndex`/`ddl()` are my naming.
- DDL names the index `IX_<table>_<keys>` and omits the database (runs in the current one).

KANBAN-DONE F-07
