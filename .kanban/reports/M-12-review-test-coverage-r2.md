# M-12 review — test-coverage, round 2

Checked at `ffc9d32`: `cargo fmt --check`, `clippy -D warnings` clean; `cargo test session` 9 ok / 1 ignored; `cargo test --release session -- --ignored` → `a_result_too_large_fails_the_query` ok.

Round 1 findings:

- `session.rs` "result too large" overwritten by `QueryDone` — fixed. `accepts()` now requires `is_running()`. The ignored test applies trailing `Rows` and `QueryDone` and asserts that `Failed("result too large")` and the arena are unchanged.
- AC6 terminal-failed guard only tested under `#[ignore]` — fixed. `a_failed_query_ignores_the_rest_of_its_stream` runs in the normal suite. If `is_running()` is dropped from `accepts`, the test fails: the status becomes `Done` and the late rows bring `row_count` to 5.
- Rows at a set with no `ResultStarted` untested — fixed. `rows_at_a_fresh_set_index_bring_their_own_columns`: if the branch is removed, the `debug_assert` in `append` panics. It also asserts the columns, the follow-up append and `Running.rows`.

The fix introduces no new defect in this facet. Ending the query on `Done` also drops late events, which is consistent with the stated invariant. `set_at`'s `resize_with` is still covered by `result_started_creates_the_set_at_its_index`.

VERDICT: accept
KANBAN-DONE M-12
