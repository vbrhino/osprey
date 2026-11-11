# R-13 review — test-coverage, round 1

All 4 acceptance criteria have a test that fails if the behaviour breaks (10 console tests pass). Gaps are edge cases only.

- src/es/console.rs:46-52 (`request_line`) — the two reject branches `path.is_empty()` and `path.contains(whitespace)` have no test. Existing tests only reach `method_of`/`split_once` failures (`FOO bar`, `GET`). A body line such as `GET the thing` or `POST ` (trailing space) is body text, not a request. Dropping either check would split bodies and no test would fail. Add one case, e.g. `"POST /a\nGET two words\nPOST "` → one request, body `"GET two words\nPOST "`.
- src/es/console.rs:27 — no test for input with no request: `""` and comments-only text → `Ok(vec![])`. A change to Err on empty input would pass unnoticed. This is the editor's initial state.
- src/es/console.rs:76 — CRLF line endings (Windows paste) and padded request lines (`GET   /a  `, tab separator) rely on `lines()` and `trim()`, untested. A refactor to `split('\n')` would leak `\r` into paths and bodies. One test with `"GET /a\r\n{\"x\":1}\r\n"` suffices.
- src/es/console.rs:98 — whitespace-only trailing lines (`"   "`) rely on `trim().is_empty()`. The trim test uses only truly empty lines. Make one of the blank lines in `body_lines_are_kept_as_written…` whitespace-only.
- src/es/console.rs `comment_lines_are_skipped` — asserts only `len` and `requests[0].body`. A `#` line between two body lines (NDJSON with an interleaved comment) is untested, and so is an indented comment (`is_comment` uses `trim_start`). Assert `requests[1]` too.

None of these is a defect in the covered behaviour.

VERDICT: accept
KANBAN-DONE R-13
