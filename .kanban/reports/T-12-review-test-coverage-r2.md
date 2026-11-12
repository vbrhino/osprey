# T-12 review — test-coverage, round 2

Fixed:
- pin sharing: tabs.rs pin test now asserts `Arc::ptr_eq(sets[1], pinned[0].1)`.
- copy-on-write: new `rows_appended_to_a_pinned_set_stay_out_of_the_pin` (pin, `set_at` append, pinned stays 2 rows, live 5). Fails if `make_mut` is replaced by in-place mutation of a shared set.
- export race: test holds a pre-export `Arc`, so the append always copies; asserts `!ptr_eq` and `before.row_count() == 2` deterministically.

Residual, non-blocking:
- src/ui/app/tests/export.rs:602 — `before` keeps the set shared whatever the export thread does, so the test no longer proves export/sort hold an `Arc::clone` rather than a deep copy. No deterministic way without blocking the writer; AC1 stays a review/grep check.

No new defect from the fixes. `cargo test -q`: lib passes, 0 failed.

VERDICT: accept

KANBAN-DONE T-12
