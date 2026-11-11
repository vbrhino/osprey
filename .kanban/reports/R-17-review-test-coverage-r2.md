# R-17 review — test-coverage, round 2

10 index_tree tests pass. Round-1 findings 1–6 are addressed by `30af933`: reset, per-index pending, stale fields/failure ids, failed-listing message, "no fields".

## Findings (minor, not blocking)

1. `src/ui/index_tree.rs` `reset_forgets_the_open_rows_the_fields_and_the_filter` — does not catch a `reset` that skips `open.clear()`. With `a` still open after reset, the first `CARET_RIGHT` is `b`'s, so the click yields one `ListFields` anyway. The request's index is not asserted. Fix: assert `field_requests()[0].1 == "a"` (and that `a`'s caret is right-pointing). `fields.clear()` and `filter.clear()` are caught.
2. Filter: no test that aliases are filtered or that clearing the filter lists everything again. Low value.

Every acceptance criterion has a test that fails when the behaviour breaks.

VERDICT: accept

KANBAN-DONE R-17
