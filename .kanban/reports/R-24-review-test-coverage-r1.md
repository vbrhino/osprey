# R-24 review — test-coverage (round 1)

Checked: `git diff build...HEAD` (src/es/readonly.rs only). Full `cargo test -q` passes (903 passed).

Criteria vs tests (`a_leading_all_is_an_index_name_not_an_endpoint`, readonly.rs:447):
- GET /_all/_search, POST /_all/_count, GET /_all/_mapping pass: covered.
- POST /_all/_bulk, POST /_all/_update_by_query, DELETE /_all refused: covered, exact refusal text asserted.
- GET /_all passes, POST /_all refused: covered.

Findings:
- src/es/readonly.rs:447 — no test that `_all` is skipped only as the FIRST segment (e.g. `GET /_all/_all`, `GET /_cluster/_all`). A bug that skips every `_all` segment, or the skip applying to a second `_all`, would pass all tests. Minor: add one refused case such as `POST /_all/_all` (expected "is not on the read-only list"). Not a criterion, so not blocking.
- src/es/readonly.rs:447 — `HEAD /_all` (index-exists check) untested; HEAD shares the GET arm, low risk. Optional.

No test is redundant or trivia: each case in the table would fail if the `_all` skip or the fall-through (GET/HEAD vs other) broke.

VERDICT: accept
KANBAN-DONE R-24
