# A-13 implement r4

## Changed
- `src/ui/tabs.rs`: existing start-clears test also asserts `messages` cleared.
- `src/ui/app/tests/tabs.rs`: tests for QueryFailed without a batch error (fallback), a stale-query Info dropped, and the Messages slot gate.
- `src/ui/app/view.rs`: `result_slots` is `pub(super)` so the slot test reaches it.
- Skipped (optional/low risk in review): `message_text` formatter extraction, live error-count tightening, slot ordering assertion.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green.

KANBAN-DONE A-13
