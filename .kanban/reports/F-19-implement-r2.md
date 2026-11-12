# F-19 implement r2

## Changed
- `src/ui/app/details.rs`, `src/ui/app/view.rs`: a `Failed` load is no longer re-requested per frame; a click on the Details tab clears the failure so the next frame asks once more.
- `src/db/catalog.rs`: size degrades to the row count on any error of the permission check or partition-stats query (`measured_size` split out); new unit test for two indexes (flags, filter, key order).
- `src/ui/app/tests/details.rs`: failed load → no request per frame, a click asks again.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1191 passed). Live details tests (14330) pass.

## Open (not done, lower weight)
- No tests for: non-table tab fallback, closed-tab answer, view-helper formatting, triggers/filter/PK live assertions, DETAILS_LOGIN precondition, not-connected path.
- `Details` state type still lives in `details_view.rs`.

KANBAN-DONE F-19
