# R-22 review — test-coverage, round 1

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green (896 passed).
Diff: `src/ui/explorer.rs` only; one new test (`a_long_object_list_scrolls_to_its_last_row`).

## Findings

1. src/ui/explorer.rs:1110 — No test fails if windowing is removed. The only new test asserts `table 0` is drawn at the top and `table 999` after a big wheel scroll. A `show_rows` that lays out all 1000 rows passes both. Acceptance criterion 2 ("lays out only visible rows") has no failing-test guard. Add an assertion at the top that `table 999` (and e.g. `table 500`) is NOT drawn, or that the drawn row count is below some bound. Same for the scrolled state: `table 0` is not drawn.

2. src/ui/explorer.rs:1110 — The test covers the `Node::Objects` path only. `Node::Columns` (`show_children_rows`, ~l.289) and the favorites list (`show_starred`, ~l.350) also go through `show_rows`, and nothing exercises them. A wrong index or missing windowing there goes unnoticed.

3. src/ui/explorer.rs:274-280 — The filter is applied before windowing (`objects` is the filtered vec, indexed by row). No test combines a filter with a long list. Bug it would catch: indexing `items[row]` instead of `objects[row]`, or sizing the spacer by `items.len()`, shows the wrong rows or the wrong scroll length. Add a test: 1000 tables, a filter that keeps a few, and assert only those are drawn.

4. src/ui/explorer.rs:488-495 — `show_rows` is a pure-ish helper with real arithmetic (`above` floor/clamp, spacers, `total - next`), but it has no direct test. Edge cases with no test that would fail:
   - `total == 0`
   - `total` smaller than the viewport
   - scrolled to the middle (rows above skipped, rows below get spacer)
   - the viewport starting mid-row (`floor`)
   - the clamp when the view is past the end
   Today only the "scroll to end" case is covered, by one end-to-end test. A test at a mid-scroll offset would also pin the top spacer: dropping `add_space(above * row_height)` still passes the current test.

5. src/ui/explorer.rs:218-250 — The "borrow, don't clone/remove" criterion has no test that the items survive the draw. `show_children` takes the `Vec` with `mem::take` and puts it back. A bug that skipped the put-back (e.g. an early return) would empty the list on frame 2. The new test draws several frames after loading, so it partly covers this. It does not cover a row that opens a nested node while its parent's items are taken (Objects → Columns, same frame). Existing arrow tests touch that path but never assert that the parent list is still intact afterwards. Add an assertion that the sibling rows remain after expanding a column list.

6. Criterion 4 (`explorer_10k` p95 ≤ 4 ms, before/after) — no benchmark or test in this diff. The criterion is a measurement the implementer reports, so no unit test is expected. Not a defect here, but the review cannot verify it from the diff; check the implement report (`.kanban-out/R-22-implement-r1.md`) for the numbers.

## Existing tests
Criterion 3 holds: the diff adds a test and changes no existing test.

VERDICT: rework

KANBAN-DONE R-22
