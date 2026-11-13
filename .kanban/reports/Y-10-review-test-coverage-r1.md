# Y-10 review — test-coverage (r1)

Ran the new tests (`a_silent…`, `a_refused…`): pass.

## Acceptance criteria
- AC1 (silent server → "No answer… host, port, TLS off", no 'os error'): covered by `a_silent_server_gets_the_same_no_answer_text_from_test_and_connect` (exact-text assert, `src/kv/worker.rs` ~1008).
- AC2 (Test and open show same text): covered in the same test via `tested == opened`.
- AC3 (refused login keeps server text): covered by `a_refused_login_keeps_the_servers_text` (~1030).

## Findings
- src/kv/worker.rs ~1008 — TLS "on" branch of `connect_text` untested; only `tls: false` asserted. A bug hardcoding "off" or inverting the flag in `connect_text` stays green on the "on" side. Add a unit test on `connect_text` with `tls: true` (needs a timeout `RedisError`, or split the TLS label into a pure helper and test that).
- src/kv/worker.rs ~393/409 — `get_connection_with_timeout` mapping (`connect_text(cfg, connect_timeout, …)`) has no test. The silent listener only exercises the read-timeout path (INFO). A blackholed host (connect timeout) could regress to 'os error' unnoticed. Weak but acceptable if a non-routable address test is judged flaky; at least say so.
- src/kv/worker.rs `test_connect_within` PING branch (`connect_text` on PING) — unreachable in the silent test (fails earlier at INFO); untested. Low value.
- src/es/worker.rs ~536 — new ES `ureq::Error::Timeout` mapping has no test. Scope says "same mapping for … ES timeouts"; a regression to the raw ureq text would not be caught. A silent local listener against `send` would test it.
- SQL — scope lists "same mapping for SQL"; the diff touches no SQL code and no SQL test. Either implementation or an explicit descope is missing; no test either way.
- ES message differs from the Redis one (no seconds/host:port form, no TLS hint); no test pins the intended wording.

## Test quality
- Both new tests catch plausible bugs (not-a-timeout misclassification, divergent Test/open text). The `repeat(4)` NOAUTH pipelining trick is slightly brittle against client changes but ok.
- Timing: silent test takes ~1–2 s real wait (budget 1 s ×2 calls); acceptable.

VERDICT: rework
KANBAN-DONE Y-10
