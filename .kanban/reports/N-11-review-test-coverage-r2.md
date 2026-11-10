# N-11 review — test-coverage, round 2

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q store::profiles` (8 passed). Diff reviewed: `339d48a..48e0031`.

## Round 1 findings

- Update path (`src/store/profiles.rs:211`) — fixed. The edited profile changes all ten stored fields, including `database` `Some`→`None`, and the test compares whole `Profile`s. If any column is missing from the SET list, the test fails.
- Name tie-break (`src/store/profiles.rs:305`) — fixed. `"5 dev"` is inserted before `"4 dev"` in the same folder and environment, and the test expects `4` before `5`. Sorting by folder and environment alone now fails.
- Delete scope (`src/store/profiles.rs:390`) — fixed. The test saves two profiles, deletes one and asserts that only the other remains. A `DELETE` without its `WHERE` now fails. Deleting the missing id again is still covered.

## New defects

None. The production change (`row.get_ref(3)?.as_str()?`) behaves the same as the old `get::<String>`. The unknown-label test still covers it.

VERDICT: accept
KANBAN-DONE N-11
