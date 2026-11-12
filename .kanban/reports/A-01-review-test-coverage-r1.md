# A-01 review — test-coverage (r1)

Ran `cargo test -q`: green.

## Findings

- src/ui/app/tests/tabs.rs:487 — Only the SQL backend (`app_on_test_channels`) is exercised for the new `Disconnected` arm in `drain_events`. The card's driving case is a dead *Redis* thread, and `Backend::events()` has Kv/Es arms. A bug where the Kv/Es receiver is not drained, or is drained differently, passes. Add a Redis (redis.rs) and/or ES test with a dropped handle. Medium.
- src/ui/app/tests/tabs.rs:487 — AC2 says "a link whose worker thread ended shows `connection thread stopped`". The test only covers a link with a running query (tab Running). The headline case, a link stuck connecting/idle with no running tab, is not asserted: after drain, `link.session.status` is never checked, and no test shows the link-level message when `query_id` is None. If `fail_link` only surfaced via the tab, this would go unnoticed. Add: connect, drop the handle before any query, drain, assert session status Failed("the connection thread stopped"). Medium.
- src/ui/app/tests/tabs.rs:503-504 — `drain_events()` is called twice with no stated purpose. The second call re-fires `thread_stopped` every frame for a still-present dead link; the test never asserts what repeated frames do (e.g. does not clobber a later status, no per-frame churn). Either assert idempotence deliberately (state unchanged, a newer status not overwritten) or drop the second call. Low.
- src/main.rs:47 — The TLS test asserts `!message.contains("CryptoProvider")` on a `ConnectFailed`. The real regression catcher is the `recv_timeout` match (a panicked thread yields `Err`), so the message assertion is near-trivia. Also `install_crypto_provider()` is called in the test, so it proves the provider works once installed but not that `main` calls it (removing the call from `main` keeps it green). Acceptable for the AC as worded; consider noting that gap. Low.
- Draining order (events held before the disconnect are applied first): covered by the `Rows` assertion (`sets.len() == 1`). No finding.
- AC3 (SQL TLS / ES https live suites): not coverable by unit tests here; not run in this review. Confirm the live suites ran green outside this review.

VERDICT: rework

KANBAN-DONE A-01
