# R-15 implement r1

## Changed
- `src/es/reply.rs` (new): `shape(req, body) -> Vec<ResultSet>`; hits, aggregations (buckets / metrics), top-level arrays, ES SQL / ES|QL columnar, leaf fallback; 5 tests.
- `src/es/mod.rs`: `pub mod reply;`
- `src/model/sort.rs`: `value_kind` maps ES types (long/integer/short/byte/double/half_float/scaled_float/unsigned_long, keyword/wildcard/constant_keyword/match_only_text, date_nanos, boolean) + test.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (866 passed).

## Open
- serde_json has no `preserve_order` (Cargo.toml off limits): keys within one object come alphabetical, so "first-seen order" holds across hits but not within a single object / `_cat` row. Needs `preserve_order` feature to be exact.
- Booleans render `true`/`false`; null → NULL; empty `hits` is skipped when `aggregations` is present.

KANBAN-DONE R-15
