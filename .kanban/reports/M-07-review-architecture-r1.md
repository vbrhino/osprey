# M-07 review — architecture, round 1

Scope checked: `git diff build...HEAD` touches only `src/db/worker.rs` (no `Cargo.toml`, `lib.rs`, `mod.rs` or other module changes). `WorkerHandle` and `spawn` match `architecture.md` exactly. Channels are `std::sync::mpsc`. The DB thread owns the `Client` in a local `Option`; nothing is shared through `Arc<Mutex<..>>`; the UI side only sends and receives. It is one `std::thread` running a tokio `current_thread` runtime with `block_on` per command, as the data-flow diagram shows. The private `ConnectError` is the only extra type; it exists so `?` works in `connect`, so it is not over-engineering. The `execute` stub's signature (`&mut Client`, `query_id`, `sql`, `events`, `notify`) is ready for M-08. `cargo fmt --check`, `clippy -D warnings` and `cargo test` all pass (51 passed).

Findings (both minor, neither blocks):

- `src/db/worker.rs:16`: the doc says "the thread ends when `commands` or `events` is dropped". That holds for `commands`. A dropped `events` is only noticed at the next `send`, so the thread keeps blocking in `recv()` until another command arrives. Why it matters: the doc promises a lifecycle the code does not have. Reword it to "…or at the next event after `events` is dropped", or drop the `events` half.
- `src/db/worker.rs:47-57`: a failed tokio runtime build is reported as `Event::ConnectFailed` before any `Connect` was sent, and then the thread exits. Why it matters: the UI's reducer treats `ConnectFailed` as the answer to a connect attempt, but here it arrives unasked, and later commands go nowhere (their `send` fails silently on the UI side). This is acceptable given the fixed `Event` enum and a near-impossible failure. A one-line comment saying it is deliberate would stop M-12/M-13 from relying on `ConnectFailed` always following a `Connect`.

VERDICT: accept

KANBAN-DONE M-07
