# A-15 review: test-coverage (r1)

Ran `cargo test -q`: all pass (1057 unit).

Every flag has a test on both sides: four query flags (`a_state_making_query_parameter_is_refused`), four body keys for `_sql` and `_query` plus `cursor` for `_sql`. Existing gate tests pass.

Findings:
- src/es/readonly.rs:~540 (`a_state_making_body_key_of_sql_or_query_is_refused`) — no test for a `_sql`/`_query` request with `body: None` or a whitespace-only body. The `filter(!trim().is_empty())` branch in `check_body` is untested. A bug that refuses bodyless `_sql` (or parses `""` as invalid JSON) would pass every test. Add a `None` case and a `"  "` case, both `is_ok`.
- src/es/readonly.rs:~565 (`a_sql_body_that_is_not_a_json_object_is_refused`) — covers `_sql` only. The `_query` path is not covered for non-object bodies. The `matches!(.. "_sql" | "_query")` dispatch could drop `_query` unnoticed for this branch. Add `/_query` to the loop.
- src/es/readonly.rs:~545 — the body loop's `assert_eq!` has no message. A failure does not name the failing `(path, key)`. Add `"{path} {key}"`. (Minor.)
- No test that a state key in the body of an endpoint outside `_sql`/`_query` (e.g. `/orders/_search` with `"keep_alive"`) is not judged by the body check. Scope is only pinned for `cursor` on `_query`. Low value; skip unless cheap.

VERDICT: accept

KANBAN-DONE A-15
