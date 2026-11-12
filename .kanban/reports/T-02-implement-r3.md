# T-02 implement — rework round 3

## Changed
- `examples/perf_core.rs`: `Scenario` gets `gate_p95`; `is_over` compares p95 for `complete_20k`, median for the rest (their budgets were set against the median). Test `complete_20k_is_gated_on_p95`: slow tail (median 0.5, p95 1.6) is over; p95 at budget is not.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1229 lib tests passed, 0 failed).
`cargo test --example perf_core` — 7 passed.
`PERF_ONLY=complete_20k cargo run --release --example perf_core` — median 0.45 ms, p95 0.6 ms, budget 1.5 ms, ok.

## Open
- Review r2 minor note (the `sales.` limit case exercises the skip, not the break) left as is: marked non-blocking.

KANBAN-DONE T-02
