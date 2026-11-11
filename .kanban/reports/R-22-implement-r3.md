# R-22 — implement report (round 3)

Only `src/ui/explorer.rs` touched. Answers the test-coverage r2 rework verdict.

## Changed

Two real defects found while writing the missing tests, both fixed:

- `spans` gave a closed table 0 lines (`usize::from(open) + columns`). With any table open, the space reserved for the rows below it was missing, so the scroll area was far too short. A closed row now counts 1; an open row counts 1 + its columns.
- Row height of the windowed lists was one text line (`tree_row_height`), but tables/views (collapsing headers) and column rows (`ui.horizontal`) are at least a button tall. New private `branch_row_height` is used for tables, views and columns; procedures, functions and starred rows keep `tree_row_height`.

Tests (each mutation-checked: removing `add_space(above)` fails four of them; drawing all rows fails the object test):

- `a_long_object_list_scrolls_to_its_last_row`, `a_long_column_list_scrolls_to_its_last_column`: now also assert the far rows are NOT drawn at the top and the first row is NOT drawn after the scroll (windowing guard).
- new `a_long_starred_list_scrolls_to_its_later_tables`: `show_starred` windowing, top spacer mid-scroll, far row absent.
- new `scrolling_past_an_open_table_lands_on_the_table_after_its_columns`: `spans` with an open row in a long objects list; failed before the `spans` fix.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green: 914 unit passed, 0 failed (5 ignored); integration 2 + 6 + 10 passed.

## perf_frames — `PERF_ONLY=explorer_10k cargo run --release --example perf_frames`

before (pre-change, round 1; card baseline p95 20,5 ms):
```
scenario                 n runs  median_ms     p95_ms     max_ms  budget_ms  over
explorer_10k         10000   30       27.3       30.4       31.0        4.0  OVER
```
after (HEAD):
```
scenario                 n runs  median_ms     p95_ms     max_ms  budget_ms  over
explorer_10k         10000   30        0.2        0.3        0.3        4.0  ok
```

## Left open

- `show_rows` for an open table assumes its body adds no more than the lines of its columns (the body's own item spacing is not counted); the drift is a few points per open table. Test tolerance covers it.

KANBAN-DONE R-22
