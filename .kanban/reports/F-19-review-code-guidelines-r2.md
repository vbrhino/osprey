# F-19 review — code-guidelines, round 2

fmt, clippy `-D warnings` and `cargo test -q` are clean.

## Round-1 findings
- Per-frame retry of `Failed` — fixed. `load_details` (src/ui/app/details.rs) returns early on `Failed`; src/ui/app/view.rs clears `Failed` only when the Details tab is clicked (`chosen`). New test `a_failed_details_load_is_asked_again_only_by_a_click` covers it.
- Size error failed the whole view — fixed. `table_size` falls back to `row_count_query` when `measured_size` errs (src/db/catalog.rs). Note: it swallows any error of the measured path, including connection errors; the row-count query then fails and surfaces the real error, so no defect.
- `Details` in the view module — taste, no action.

## New defects from the fixes
None.

VERDICT: accept

KANBAN-DONE F-19
