# M-07 review — test-coverage, round 2

Scope: `git diff build...HEAD` = `src/db/worker.rs` (r2 commit `a3d9673`). `cargo fmt --check`, `clippy -D warnings` clean; `cargo test -q db::worker` → 7 passed, 3 runs, 0.20 s each.

## r1 findings

| r1 | status |
|---|---|
| 1 connect-timeout branch untested | fixed: `a_silent_server_times_out_the_connect` — the listener stays bound while nothing accepts, so the handshake completes from the backlog and the pre-login gets no reply. It goes through the `spawn_with_connect_timeout` seam with 200 ms and pins `"connect timeout"`. It fails if the timeout or message changes, or if the error comes early |
| 2 `version_line` untested | fixed: pure `&str` helper, real 4-line `@@VERSION` sample + empty input |
| 3 notify test ignored event kind | fixed: asserts `[QueryFailed{1}, Disconnected]` |
| 4 empty `ConnectFailed` message accepted | fixed: `if !message.is_empty()` |

## AC → test

All six ACs now have a test that fails if the behaviour breaks. The exception is AC5's live `Connected` round-trip, which the card assigns to the overseer, and its "first line" half is unit-tested.

## Findings

None actionable. The open points in implement-r2 are reasonable deferrals and need no test this card:
- `send` → false when `events` is dropped: observing it would need a sleep, so the test would be flaky.
- the `NoVersion` branch needs a live server.
- the connected `execute` stub is replaced in M-08.

VERDICT: accept
KANBAN-DONE M-07
