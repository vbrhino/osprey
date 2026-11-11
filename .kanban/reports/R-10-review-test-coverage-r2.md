# R-10 review — test-coverage (round 2)

`cargo test -q`: 902 lib tests pass.

Round 1 findings:

- Blank-line skip — fixed. `blank_lines_are_not_redis_commands` covers `"GET a\n\n  \nGET b\n"` and `""`. It fails if the `is_empty()` skip is removed.
- `Kind::check_read_only` had no direct test — fixed. Two tests cover it:
  - `each_kind_classifies_in_its_own_language` pins the exact reason strings per engine, so swapped arms fail.
  - `a_redis_script_is_classified_line_by_line_to_its_last_line` covers an all-read multi-line script and a write on the last line.
- Redis routing of `App::kind` / `gate_for` — fixed. `a_redis_read_on_a_confirming_database_runs_without_asking` (`src/ui/app/tests/redis.rs`) fails if the kind falls back to `Kind::default()`. The SQL classifier would turn `GET a` into a write dialog, and the test asserts no dialog and a sent command. It complements the existing `a_redis_write_on_a_confirming_database_asks`.

New defects from the fix: none. The commit only adds tests, and none of them is trivial or duplicates another.

The plan-request call site in `src/ui/app/run.rs` stays untested for Redis. That path is SQL-only, so I did not raise it.

VERDICT: accept
KANBAN-DONE R-10
