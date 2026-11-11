# R-15 implement r2

## Changed
- `src/es/reply.rs`: `aggregation_set` returns `ResultSet` (no `Option`); `object_rows` doc says non-object items are skipped; 7 new tests: column types (long / mixed keyword / hit without `_source`), hits-set rule (empty alone, hits + aggregations), bucket edge cases (numeric key fallback, missing doc_count / sub-aggregation, `value`-less sub-aggregation, aggregation order), aggregation leaf fallback, short columnar rows, scalar / null bodies, mixed arrays.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (873 passed).

## Open
- `serde_json` has no `preserve_order` (Cargo.toml off limits): keys within one object, and aggregation names, come sorted, not in response order. Test documents it.
- `shape` ignores `req` (signature fixed by architecture); `null` body → no sets (worker must accept an empty Vec).
- Quadratic column lookup per hit left as is (not in scope).

KANBAN-DONE R-15
