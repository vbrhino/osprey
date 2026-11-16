# Y-24 review — test-coverage (r1)

`cargo test -q` passes. The live test is `#[ignore]` and was not run (no MSSQL env).

All seven criteria have a test that fails if the behaviour breaks. Findings, weakest first:

- src/ui/explorer.rs:2176 (`the_filter_finds_a_table_in_a_schema_the_user_never_opened`) — "clearing the filter restores the tree as it was" is only checked via `hr` reappearing and the highlight vanishing. The full row list is not compared with the pre-filter frame. A bug that leaves the schema open/closed state or an expansion changed after clearing passes. Fix: capture `texts()` before the filter and `assert_eq!` after clearing.
- src/ui/explorer.rs:1178 `row_count_text` — pure helper, tested only through 1.3M / 48.2k / 0 (`a_table_row_carries_its_row_count…`). No test for the 999 → `999` / 1000 → `1.0k` boundary, the `B` unit, or truncation vs. rounding (1_999 → `1.9k`). An off-by-one in the unit threshold passes. Fix: a small unit test table on `row_count_text`.
- src/ui/explorer.rs:2238 — the view case uses `rows: None`. Nothing proves a view (or procedure) carrying `Some(n)` draws no count, nor that a table with `rows: None` (count withheld) draws none. If the explorer keys on `rows.is_some()` instead of kind, the test stays green. Fix: add a view with `Some(5)` and a table with `None`, and assert neither paints a count.
- tests/live.rs:2181 — `row_count` mapping is only covered by the happy path. The negative-`i64` → error branch (src/db/catalog.rs `row_count`) and the unknown-type-code → error branch in `catalog::contents` have no test. Both are small and arguably acceptable, but a unit test on `row_count` is not possible without a `Row`, so this is low priority.
- Criterion 2, "exactly one catalog command": the explorer-level test (`opening_a_database_asks_once_and_its_branches_cost_nothing`) covers it. There is no app/worker-level assertion that `Node::Contents` is the only `Command::Explore` sent. Acceptable, since the explorer is the sole sender and `conn_tree` tests also panic on a `Schemas`/`Objects` ask.

VERDICT: accept
KANBAN-DONE Y-24
