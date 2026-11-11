# Review brief A-01 — facet: test-coverage

You review ONE facet of card A-01. You do not fix anything; you do not commit.

## The card
## Story

As a user of a hosted Redis over TLS, I want to connect, and when a connection thread dies, I want to be told, so that a link never hangs on connecting.

## Scope

- one rustls `CryptoProvider` installed at start (before any thread)
- a closed event channel of a link becomes "connection thread stopped" on that link and its tabs

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a `rediss://` connect (TLS profile against a TLS-less server is fine: it must end in `ConnectFailed`) never panics the thread (test)
- [ ] a link whose worker thread ended shows `connection thread stopped` and its running tab fails (test with a dropped fake handle)
- [ ] SQL TLS and ES https keep working (live suites green)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
