# Y-44 review — architecture (r2)

fmt, clippy -D warnings, cargo test: all green.

r1 findings
- `_score` scanned filter context — FIXED. `scores` now starts at `query`, skips filter/must_not/post_filter/aggs/highlight, and requires a clause body to be an object; tests cover filter chip, field named `match`, aggs, no body, bad JSON, and the console of an index tab end to end. No new defect seen.
- `1 statu` singular — FIXED. `singular`/`plural` handle ies/es/s, keep `status`/`address`-style names; no new defect seen.
- Contract drift — NOT FIXED. `column_widths` still has the extra `documents: bool` parameter and `GridView` the `documents` field, but `.kanban/architecture.md:456-457` and `:916-917` still list the old signature/struct (no .kanban change in `git diff build...HEAD`). The brief demands the exact listed public signatures. Fix: update both architecture.md entries (or drop the public param), one line each.

Changes since r1 that I checked (instant shape tightening, `column_types` laziness, `weak_column` match on `TabSource`, `spans_indexes`): no new defects.

VERDICT: rework

KANBAN-DONE Y-44
