# M-07 — implement report (r1)

Branch `M-07`, commit `b4a83b9` — `src/db/worker.rs` only (+279 / -1, the file was the M-01 stub).

## What landed

| item | notes |
|---|---|
| `WorkerHandle { commands, events }` | exactly the signature in `architecture.md`, `///` on both fields |
| `spawn(notify)` | two `std::sync::mpsc` channels + one `std::thread`; thread runs `run` |
| `fn run(..)` (private) | builds `tokio::runtime::Builder::new_current_thread().enable_all().build()`; on error sends `ConnectFailed { message: e.to_string() }` and returns. Then `while let Ok(cmd) = cmd_rx.recv() { if !runtime.block_on(handle(..)) { break } }` over `let mut client: Option<Client<Compat<TcpStream>>> = None` |
| `async fn handle(..) -> bool` (private) | `Connect` → `tokio::time::timeout(CONNECT_TIMEOUT, connect(..))`: success stores the client and sends `Connected { server }`; driver/IO error → `ConnectFailed { message: e.to_string() }`; timeout → `ConnectFailed { message: "connect timeout" }`. `Execute` with a client → `execute(..)`, without → `QueryFailed { query_id, message: "not connected" }`. `Disconnect` → `*client = None` + `Disconnected`. `Shutdown` → `false` (loop ends) |
| `async fn connect(..)` (private) | `cfg.to_tiberius()` → `TcpStream::connect(config.get_addr())` → `set_nodelay(true)` → `Client::connect(config, tcp.compat_write())` → `simple_query("SELECT @@VERSION")?.into_row()` |
| `fn version_line(&Row) -> String` (private) | first column as `&str`, first line only |
| `async fn execute(..) -> bool` (private stub) | `QueryFailed { query_id, message: "execute: not implemented" }`; M-08 fills it |
| `fn send(events, notify, event) -> bool` (private) | send, then `notify()`; false when the UI dropped the receiver → thread ends |
| `enum ConnectError` (private) | `Io(io::Error)` / `Driver(tiberius::error::Error)` / `NoVersion`; one `e.to_string()` at the call site. Not in `architecture.md`, but private — no public item added |

`CONNECT_TIMEOUT = Duration::from_secs(10)`. No new dependency, `Cargo.toml` untouched, no `#[allow]`,
no `unwrap()`/`expect()` outside `mod tests`.

## Tests (5, no server)

| test | bug it catches |
|---|---|
| `connect_to_a_closed_port_reports_connect_failed` | a swallowed connect error leaves the window waiting for a `Connected` that never comes; `recv_timeout(5 s)` pins the bound |
| `execute_without_a_connection_answers_its_own_query` | a wrong `query_id` (or `0`) is dropped by the UI → no feedback at all; also pins message `not connected` |
| `notify_fires_once_per_event` | 0 notifies → window stays unpainted; 2 → repaint storm. Counts events and notifies after the thread has ended (Shutdown), so no sleep/race |
| `shutdown_ends_the_thread` | `Shutdown` ignored → thread and its connection outlive the window |
| `dropping_the_commands_sender_ends_the_thread` | loop ignores a closed channel → thread spins/waits forever |

Mutation check (scratch, reverted): no `notify()` → killed by test 3; `Shutdown => true` → killed by
test 4; `recv()` error ignored (`continue`) → killed by test 5; `query_id: 0` **in the execute stub** →
survives (that path needs a connection, see open points).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt` no changes (`cargo fmt --check` clean), clippy no warnings,
`cargo test -q` → `test result: ok. 51 passed; 0 failed; 1 ignored` (ignored = M-03's 4 GiB test);
`cargo test -q db::worker` → 5 passed, run 3× with the same result.

## Open points

- AC5 (`Connected { server }` from a live `SELECT @@VERSION`) and AC6 (10 s timeout → `connect timeout`)
  have no test: the first needs a server, the second would cost a 10 s test. Both code paths are there;
  AC6's message is a literal, not tokio's `Elapsed` text.
- The `send` → false path (UI dropped `events`) ends the thread but is untested: observing "the thread
  stopped" after the receiver is gone only works with a sleep, which would be a flaky test.
- `execute` stub path (connected) is untested and untestable without a server; M-08 replaces it.
- `Connect` while already connected replaces the client (old one dropped); a failed `Connect` leaves an
  existing connection in place. Not in the card; reconnect is deferred scope.

KANBAN-DONE M-07
