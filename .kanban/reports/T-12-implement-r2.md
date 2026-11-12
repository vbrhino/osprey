# T-12 implement r2

Addresses test-coverage review r1 (rework) and the code-guidelines nit.

## Changed
- `src/ui/tabs.rs`: pin test asserts `Arc::ptr_eq` between the live and the pinned set.
- `src/ui/app/tests/export.rs`: rows-arriving test now holds the pre-append `Arc`, asserts the append copied (`!ptr_eq`) and the shared set kept 2 rows (deterministic, not dependent on thread timing); new `rows_appended_to_a_pinned_set_stay_out_of_the_pin` tests `set_at` copy-on-write.
- `src/ui/app/ai.rs`: `.map(std::sync::Arc::as_ref)` instead of `&**set`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1320 passed, 0 failed).

## Open
- p95 of `clone_set_1m` stays ungated (`gate_p95: false`), as before; not in the criteria.

KANBAN-DONE T-12
