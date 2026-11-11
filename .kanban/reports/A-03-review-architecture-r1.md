# A-03 review — architecture, round 1

Scope checked: `git diff build...HEAD` (5 commits, 5 files). The diff touches only files inside the card's boundaries: `src/db/worker.rs`, `src/kv/worker.rs`, `src/ui/app/tests/tree.rs`, `tests/live.rs`, `tests/live_redis.rs`. No `Cargo.toml`, `lib.rs`/`mod.rs`, protocol or UI production code is changed. It adds no public items and no `Event` variant, so the fixed interfaces in `architecture.md` are unchanged. Threading holds: the DB/Redis thread owns the client inside its `Slot`. Every reopen runs on the worker thread, and the channels are still `std::sync::mpsc`. No new shared state. The cancel path (architecture.md:49-53) keeps its contract: reconnect, `USE` back, `QueryFailed "cancelled"`, then `ContextChanged` only when the key differs. `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` are green.

## Findings

- `src/db/worker.rs:234` / `:243`, `src/kv/worker.rs:193` / `:199` — `reopens` and `failure_of` split the same commands twice: `reopens(cmd)` is exactly `failure_of(cmd, _).is_some()`. Because `failure_of` is only called after `reopens` returned true, the `is_none_or` fallback at `src/db/worker.rs:351` and `src/kv/worker.rs:262` can never take its `None` branch. Why it matters: when a command is added, both lists must be edited and kept in step. A single `failure_of` returning `Option<Event>` (where `None` means "does not reopen") would encode the rule once. This is minor duplication, not a defect.
- `src/db/worker.rs:298` (`checked`) — every failed catalog, definition, explorer or health read now sends an extra `SELECT 1`. That includes ordinary text failures such as permission denied or a missing object. If the socket is half-open, this probe has no timeout and can stall the DB thread, just like any other query. Why it matters: it adds no new threading risk, because the UI never awaits it. But it is a second detection mechanism that the Redis twin does not have (Redis reads the error kind instead). Acceptable, but `architecture.md` should name it if the design is meant to stay symmetric.
- `architecture.md` (Threads and data flow, around lines 30-61) — nothing describes the new `Lost` state. Without it, a reader cannot learn three rules that only exist in the code:
  - a run that hits the loss fails with "…reconnecting on the next run" and sends no `Disconnected`;
  - the next user command reopens once, sending `Connected` and then `ContextChanged`;
  - a failed reopen sends the command's own failure event, then `Disconnected`, and health polls never reopen.
  
  Why it matters: the code now deviates from the documented flow. The card could not edit this file (it is outside its boundaries), so the overseer should add it. This is not rework for the card.

The implementer flagged an open point that I confirmed: when a reopen triggered by the explorer or a key scan fails, the reason travels in `ExploreFailed`/`ScanFailed`, and the UI then gets `Disconnected`. `src/ui/session.rs:69` and `src/ui/app.rs` show that reason nowhere, so for those paths AC3 "Disconnected with the reason" is only met on the event stream, not on screen. A fix needs `src/ui/app.rs` or `src/ui/session.rs`, both outside the boundaries. Overseer decision; not counted against this facet.

VERDICT: accept

KANBAN-DONE A-03
