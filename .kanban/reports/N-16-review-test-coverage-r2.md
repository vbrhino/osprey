# N-16 review — test-coverage (r2)

Checked: `git diff bb454eb..57c806b -- src/ui/explorer.rs`. `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (193 passed); 10 explorer tests pass.

## r1 findings

- `contains_ignore_case` untested — fixed: `the_filter_matches_a_part_of_the_name_ignoring_case` covers empty filter, mid-name match, case mix both ways, longer needle, partial-prefix-then-match (`aab`/`ab`), non-ASCII fold, caseless letter. Each named mutation now fails.
- `is_favorite` untested — fixed: `a_favorite_is_a_schema_and_a_name_in_one_database` covers other schema, other database, swapped name.
- stored items never asserted — fixed: `stored(..)` checks the exact items after `apply`, `None` on the rejected other-node answer, unchanged `Loading(id)` after a stale failure, and `Failed(message)` after a failure.
- reset of pending requests untested — fixed: reset test now holds a loaded and a pending node, asserts both gone, and the late answer of each rejected.
- `Copy name` untestable — fixed: `qualified_name` extracted, tested with `]`; `select_top_sql` reuses it and its test still pins the full output.

## New code

- `retry` (toggle-only retry of a failed node) is pinned by `one_failure_costs_one_retry`: a retry while loading returns `None`, a second failure retries under a new id. The `!contains_key` guard and `retry_toggled` sit in drawing code (exempt). No new defect found.

## Findings

None.

VERDICT: accept
KANBAN-DONE N-16
