# P-05 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/worker.rs` and `tests/live.rs` (plus the card move). No `Cargo.toml`, `lib.rs`, `mod.rs` or protocol change. `WorkerHandle { commands, events, cancel: Arc<AtomicBool> }` and `spawn` match architecture.md. The flag is the one allowed shared state; channels stay `std::sync::mpsc`; the client stays on the DB thread; the UI only stores the flag. Cancel follows the documented design: 50 ms `tokio::time::timeout` around the pending future (`wait_for`), drop stream and client, reconnect with the kept `ConnConfig`, `USE` the last known database, `QueryFailed("cancelled")`, then `ContextChanged` through `report_context`. A failed reconnect sends `Disconnected` and leaves `connection = None`. The open set is flushed before `Cancelled` propagates, so rows already sent stay sent. `fmt`, `clippy -D warnings` and `cargo test` are clean.

Findings (none blocking):

- src/db/worker.rs:544-559 — `execute` drops the `bool` that `send` returns and always returns `Ended::Reported`. When the UI has dropped its receiver, the worker still runs a context query before it sees the closed channel. Before this card it returned `false` at once. Fix: map a `false` from `send` to `Ended::Gone`. Matters only at shutdown; it keeps the "false = UI gone" contract that the other arms follow.
- .kanban/architecture.md:58 — "Cancel / timeouts are deferred (tiberius has no attention signal)" contradicts lines 45-50 and this card. It is out of this card's file scope, so the overseer should remove the line or narrow it to timeouts.
- Note: architecture.md:50 also clears the flag at the start of `Explain`. `Explain` is still a placeholder here (worker.rs:267), so that belongs to the plans card. Not a gap in P-05.

VERDICT: accept
KANBAN-DONE P-05
