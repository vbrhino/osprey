# M-07 — implement report (r2, rework)

Round 1 is on the branch (`b4a83b9`); this round is `a3d9673`. Only `src/db/worker.rs` changed
(+79 / -33). Verdicts: architecture accept, code-guidelines accept, test-coverage **rework**.

## Findings fixed

| finding | fix |
|---|---|
| test-coverage 1: connect-timeout branch untested (AC names the exact message) | `spawn` now delegates to a private `fn spawn_with_connect_timeout(notify, connect_timeout)`; the timeout is threaded through `run` → `handle` → `tokio::time::timeout(connect_timeout, ..)`. New test `a_silent_server_times_out_the_connect`: `std::net::TcpListener::bind("127.0.0.1:0")` (never accepted, the socket sits in the backlog), 200 ms budget, asserts `ConnectFailed { message } if message == "connect timeout"` |
| test-coverage 2: `version_line` untested, "first line" only checked live | `version_line` now takes `&str` (caller does the `try_get`); new test `version_line_keeps_the_first_line_of_the_server_value` with a real 4-line `@@VERSION` sample plus `"" → ""` |
| test-coverage 3: notify test counted events but not their kind | collects the events and asserts `[QueryFailed { query_id: 1, .. }, Disconnected]` then `len == 2` — first and only assertion of `Event::Disconnected` |
| test-coverage 4: `ConnectFailed { .. }` accepted an empty message | `matches!(event, Event::ConnectFailed { message } if !message.is_empty())` |
| code-guidelines: `Io` used `#[error("{0}")]` with `#[from]` (message printed twice in a chain) | both `Io` and `Driver` are `#[error(transparent)]` |
| code-guidelines: `row.get::<&str,_>(0)` panics on a failed conversion; NULL → `""` but no row → `NoVersion` (two failure paths) | `let Ok(Some(version)) = row.try_get::<&str, _>(0) else { return Err(ConnectError::NoVersion) };` — one failure path, nothing can panic; `version_line` is now pure |
| code-guidelines + architecture: `WorkerHandle` doc promised the thread ends when `events` is dropped | doc: "dropping `commands` ends it, dropping `events` at its next event" |
| architecture: runtime-build failure sends an unasked `ConnectFailed` then exits | one-line comment: deliberate, the thread's last word, no other Event says it never started |
| code-guidelines: test comments were two lines | all seven are one line |

## Mutation check (scratch, reverted)

| mutant | result |
|---|---|
| `handle` uses `CONNECT_TIMEOUT` instead of the passed `connect_timeout` | killed by `a_silent_server_times_out_the_connect` (5 s recv window expires) |
| message `"connect timed out"` instead of `"connect timeout"` | killed |
| `version_line`: `.lines().last()` | killed |
| `Disconnect` sends `QueryFailed` instead of `Disconnected` | killed by `notify_fires_once_per_event` |
| `Ok(Err(e))` branch sends an empty message | killed by the non-empty assertion |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt` no changes (`cargo fmt --check` clean), clippy no warnings,
`cargo test -q` → `test result: ok. 53 passed; 0 failed; 1 ignored` (ignored = M-03's 4 GiB test).
`cargo test -q db::worker` → 7 passed, run 3× with the same result (0.20 s, the timeout test costs 200 ms).
No `#[allow]`, no `unwrap()`/`expect()` outside `mod tests`, `Cargo.toml` untouched.

## Open points

- Two tests now reach past the public API, both at the reviewer's request and against the card's
  "no tests of private helpers": `a_silent_server_times_out_the_connect` uses the private
  `spawn_with_connect_timeout` seam (still exercises the whole `spawn` → `Connect` → event path), and
  `version_line_keeps_the_first_line_of_the_server_value` tests the pure helper, because the "first
  line" rule has no public path without a live server. `spawn`'s public signature is unchanged.
- AC5 (`Connected { server }` from a live `SELECT @@VERSION`) still only checked live by the overseer;
  its "first line" half is now unit-tested.
- AC6 at the real 10 s is not tested — the seam tests the same branch at 200 ms.
- The `send` → false path (UI dropped `events`) still has no test: observing that a thread stopped after
  its receiver is gone only works with a sleep, which would be flaky.
- `execute` stub path (connected) untested; M-08 replaces it.

KANBAN-DONE M-07
