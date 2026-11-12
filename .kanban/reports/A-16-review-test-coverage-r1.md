# A-16 review: test-coverage r1

`cargo test -q` passes. Findings:

- src/es/worker.rs:573 (`encode_non_ascii`) — only exercised by the `#[ignore]` live test. A regression (e.g. encoding in `send` removed, or `%` / ASCII bytes double-encoded) passes the default suite. Add a mock-server test that runs `GET /индекс/_search` and asserts the request line is `GET /%D0%B8%D0%BD%D0%B4%D0%B5%D0%BA%D1%81/_search HTTP/1.1`, plus a case that `/a%20b?x=1` stays untouched.
- src/es/worker.rs:~1136 — the list_indices test checks the request line but not the body. `size` = N (the `limit`) is what makes one call cover N indices; hardcoding the default 10 would pass and truncate counts for >10 indices. Assert the body contains `"size":2` (and `_index` terms).
- src/es/worker.rs `top_level_docs` — `limit == 0` early return (no request when no indices are listed) is untested; a regression would send a `size:0` terms agg for an empty cluster.
- src/es/console.rs `quoted_literals` / `literal_open_after` — the single test covers one happy path. Untested edge cases where the two diverge or break the parse:
  - unterminated `"""` (must not swallow later requests silently or panic; define the result);
  - `"""` inside a normal JSON string (`"a\"\"\"b"`, `"x\"\"\"y"`), which `literal_open_after` counts but `quoted_literals` skips;
  - two literals on one line;
  - a literal containing `"` or `\` (JSON escaping through `serde_json::to_string`);
  - a literal at body start/end, and `"""` on a request's first body line.
  The line-parity scan and the byte scan are separate implementations of the same state; a mismatch splits or merges requests. Add 2–3 small tests.
- src/es/console.rs, the triple-quote test — the AC example `"""multi\nline"""` (plain, no request-like or comment-like line inside) is covered only indirectly via the combined test. Acceptable, but a minimal AC-shaped test would pin it separately from the "GET inside literal" behaviour.
- src/es/console.rs, the indented-line test — missing the opposite edge: a body line that starts with a method word and is indented, inside JSON (`{"a":\n  GET /x}` is not valid JSON anyway), and an indented comment (`  # c`). Check that `  # c` is still a comment; the old column-0 rule is gone and no test pins the interaction.
- Scope items "per-request timeout setting and cancel that aborts the socket" have no code or tests in this diff. They are not named in the acceptance criteria, so not a defect here; noted for completeness.

VERDICT: rework

KANBAN-DONE A-16
