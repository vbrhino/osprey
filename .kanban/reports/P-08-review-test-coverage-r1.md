# P-08 review — test-coverage r1

Findings:

- tests/live.rs:1650 (`a_database_answers_its_objects_with_their_columns_in_declared_order`) — columns `id`,`name` are also alphabetical order; a catalog query that sorts by column name (or loses `column_id` ordering) still passes — AC "columns `id`, `name` in order" is not proven. Create the table (or a second one, e.g. `dbo.o (b int, a int)`) with declared order != alphabetical and assert it.
- tests/live.rs (definition test) — no test of `DefinitionFailed` with a live connection (unknown object → `not found: ...`). The AC's `Err` → `DefinitionFailed { request_id, message }` arm in worker.rs:~300 is only covered for "not connected"; a bug that maps `Err` to something else (wrong request_id, swallowed, `Definition` with empty text) goes unseen. Add a live case for `dbo.no_such_object` asserting `DefinitionFailed` with the same request_id.
- tests/live.rs:1650 — catalog test asserts only `dbo.t`; it never checks the answer is for the asked database beyond the echoed `database` field. Session sits in tempdb, so an unqualified query would be caught only if tempdb lacks `dbo.t`; fine today, but nothing else asserts `dbo.v` is a `View` kind. Minor; optional.

VERDICT: rework

KANBAN-DONE P-08
