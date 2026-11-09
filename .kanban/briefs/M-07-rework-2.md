# M-07 — DB worker thread: connect, disconnect, shutdown

You implement card M-07 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-07-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/db/worker.rs`: `WorkerHandle` and `spawn(notify)` exactly as in `.kanban/architecture.md`.
Acceptance criteria in the card; the first four need tests (no server needed).

## Constraints
- `spawn` creates two `std::sync::mpsc` channels and a `std::thread`. In the thread build
  `tokio::runtime::Builder::new_current_thread().enable_all().build()`; on error send `ConnectFailed` and return.
- Loop: `while let Ok(cmd) = cmd_rx.recv()` → `rt.block_on(handle(...))`. State: `Option<tiberius::Client<Compat<TcpStream>>>`.
- One private `fn send(tx, notify, ev) -> bool`; if the UI dropped the receiver, end the thread.
- Connect: `let config = cfg.to_tiberius();` → `TcpStream::connect(config.get_addr())`, `set_nodelay(true)`,
  `Client::connect(config, tcp.compat_write())`, all inside `tokio::time::timeout(10s)`.
  Then `client.simple_query("SELECT @@VERSION").await?.into_row()` → first column `&str`, first line.
  Errors → `ConnectFailed { message: e.to_string() }`.
- `Disconnect` → drop the client, send `Disconnected`. `Shutdown` → return from the loop.
- `Execute` with a client → `async fn execute(client, query_id, sql, tx, notify)` stub (M-08 fills it).

## Pointers
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tiberius-0.13.0/src/lib.rs` (top doc: the tokio connect example) and `tiberius-0.13.0/src/client.rs` in the same directory.
- `src/db/protocol.rs`, `src/conn/config.rs` (done).

## Boundaries
Only `src/db/worker.rs`.

## Acceptance criteria
- [ ] `Connect` to a closed port (127.0.0.1:1) yields `ConnectFailed` within 5 s
- [ ] `Execute` while not connected yields `QueryFailed` with the same `query_id` and message `not connected`
- [ ] `notify` is called once after every event sent
- [ ] `Shutdown`, or dropping the `commands` sender, ends the thread: `events.recv()` then returns `Err`
- [ ] on connect success the thread sends `Connected { server }` with the first line of `SELECT @@VERSION` (checked live by the overseer)
- [ ] connect has a 10 s timeout → `ConnectFailed { message: "connect timeout" }`

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# M-07 review — test-coverage, round 1

Scope: `git diff build...HEAD` = `src/db/worker.rs` only. `cargo fmt --check`, `clippy -D warnings`, `cargo test` (5 worker tests) green.

## AC → test

| AC | Test | Catches a break? |
|---|---|---|
| closed port → `ConnectFailed` ≤ 5 s | `connect_to_a_closed_port_reports_connect_failed` | yes |
| `Execute` unconnected → `QueryFailed{same id, "not connected"}` | `execute_without_a_connection_answers_its_own_query` | yes (id 7 ≠ default, message pinned) |
| `notify` once per event | `notify_fires_once_per_event` | yes for Execute/Disconnect paths |
| `Shutdown` ends thread | `shutdown_ends_the_thread` | yes (sender kept alive, so only Shutdown can end it) |
| dropped `commands` ends thread | `dropping_the_commands_sender_ends_the_thread` | yes |
| connect success → `Connected{first line of @@VERSION}` | none (live by overseer) | see finding 2 |
| 10 s timeout → `ConnectFailed{"connect timeout"}` | **none** | see finding 1 |

## Findings

1. `src/db/worker.rs:90` — the connect-timeout branch (`Err(_) => ConnectFailed { "connect timeout" }`) has no test; an AC names it with an exact message. Deleting the `tokio::time::timeout` wrapper, changing the message, or mapping it to `Connected` all pass the suite; without the timeout a black-holed host hangs the worker forever (every later command queues behind it). Cheap fix: pass the timeout into `run`/`handle` (`spawn` keeps `CONNECT_TIMEOUT`), bind a `std::net::TcpListener` on `127.0.0.1:0` that accepts and never answers, connect with ~200 ms, assert `ConnectFailed { message } if message == "connect timeout"`. If parameterising is unwanted, the same listener test at the real 10 s is acceptable, maybe `#[ignore]`d.
2. `src/db/worker.rs:136` — `version_line` (pure: first line of `@@VERSION`) is untested and the AC's "first line" rule only gets checked live. Taking `&str` (caller does `row.get::<&str,_>(0).unwrap_or_default()`) makes a unit test trivial: multi-line `@@VERSION` sample → first line; empty → `""`. Catches `.lines().last()` / returning the whole string.
3. `src/db/worker.rs:251` — `notify_fires_once_per_event` counts events but not their kind; a `Disconnect` that sent `ConnectFailed` (or a second `QueryFailed`) still passes, and no other test asserts `Event::Disconnected`. Collect the events and assert `[QueryFailed{1,..}, Disconnected]`.
4. `src/db/worker.rs:203` — `matches!(event, Event::ConnectFailed { .. })` accepts an empty message; the UI shows this message to the user. Add `if !message.is_empty()` to catch an error mapping that loses the text (e.g. `#[error("")]`).

Finding 1 is an acceptance criterion with no test; 2–4 are small hardening.



