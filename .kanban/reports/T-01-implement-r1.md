# T-01 implement r1

## Changed
- `src/ui/history.rs`: `show_row` lays out the right-aligned labels (run count, age) first; the preview takes the remaining width with `.truncate()`; hover still shows the full SQL. New unit test `a_long_query_ends_left_of_the_run_count` (400+ char query, 300-pt panel: preview rect right <= run-count left; hover shows full query).
- `tests/uat/sql.rs`: UAT `a_long_history_row_ends_before_its_labels`; screenshot `target/uat/a_long_history_row_ends_before_its_labels/01-long-history-row.png` shows `…` before `1×`, no overlap.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1227 passed). UAT run against 127.0.0.1:14330: passed.

## Open
- UAT screenshot lives in `target/` (not committed).

KANBAN-DONE T-01
