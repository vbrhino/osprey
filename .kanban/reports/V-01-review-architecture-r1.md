# V-01 review — architecture (r1)

Scope checked: `git diff build...HEAD` (2 commits). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green.

Conforms:
- `allowance: Arc<AtomicU64>` on `WorkerHandle`, beside `cancel` (architecture.md "Row limit"). `WorkerHandle` becomes its own struct instead of `Handle<Command>`; matches the `db/worker.rs` signature block, `kv`/`es` keep `Handle<C>`.
- `Event::Paused { query_id, rows }` sits in `engine/event.rs`, which owns `Event` (T-06; `db::protocol` re-exports it). Correct place, not `db/protocol.rs`.
- Outside `db/worker.rs`: the ignore arm in `ui/app/events.rs`, the exhaustive match in `ui/session.rs` (needed to compile), and struct literals in tests/examples. No `Cargo.toml`, `lib.rs` or `mod.rs` changes.
- Threading: the pause polls `cancel`/`allowance` on the DB thread's runtime with `CANCEL_POLL`, the same way `cancellable`/`wait_for` do. The UI never blocks. Channels stay `std::sync::mpsc`. While paused, the worker reads no commands; this matches the existing in-query rule (architecture.md:49).
- Flush, then `Paused`, then wait. Rows are counted per run across batches (`Progress`). `Script`/`Progress` are plain structs that keep `query`/`execute` under clippy's argument limit. No traits or generics.

Findings (none blocking):
- src/db/worker.rs:80: the per-run contract is undocumented. The worker resets `cancel` on every command but never resets `allowance`. Who stores the limit before each `Query` (the UI, per architecture "run's allowance")? Today nothing writes it, so it stays `u64::MAX` and has no effect. V-02 will inherit a stale raised value if it forgets. Say on the field that the UI stores it before every run.
- src/db/worker.rs:1374 vs 1387: the hoisted `if open.is_none() { continue; }` makes the later `let Some(..) = open.as_mut() else { continue; }` a dead branch. Two guards for one case. Small simplification only.
- Overseer: the `WorkerHandle` block in `.kanban/architecture.md` (~line 378) does not list `allowance` yet. Adding it is a doc update for the overseer, not this card.

VERDICT: accept
KANBAN-DONE V-01
