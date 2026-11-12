# T-02 implement r1

## Changed
- `src/ui/complete.rs`: `Needle` (folded chars + lowercase ASCII bytes); ASCII byte fast path in `match_class`; `fold` ASCII fast path; `object_class` builds `schema.name` in a reused buffer (no `format!`); `objects_in` stops after `limit` prefix matches; one test (limit keeps prefix scan order, still reaches substring matches).
- `examples/perf_core.rs`: scenario `complete_20k` (20 000 objects x 12 columns, tails `SEL`, `SELECT * FROM obj`, `SELECT * FROM Obj_7 o WHERE o.col`), budget 1.5 ms.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.
`PERF_ONLY=complete_20k PERF_RUNS=100 cargo run --release --example perf_core`: median 0.3 ms, p95 0.6 ms, max 0.8 ms (was ~5-6 ms).

## Open
- none

KANBAN-DONE T-02
