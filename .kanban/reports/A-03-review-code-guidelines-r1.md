# A-03 review — code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean. No `#[allow]`, no dead code, no stray debug output in the diff.

Findings (all minor):

- src/db/worker.rs `reconnect_after_cancel` (`let database = context.as_ref().map(|key| key.database.clone())`) — needless `String` clone; `key.database.as_str()` borrows and the borrow ends before `reopened.context = context` moves it — avoidable allocation.
- src/db/worker.rs `reopens` vs `failure_of` — the same set of commands (`Connect | Health | Disconnect | Shutdown`) is spelled out twice; adding a command means updating both, and only `failure_of` is exhaustive. `reopens` could be `failure_of`-shaped or the list shared — drift risk.
- src/kv/worker.rs `execute` doc comment — rewrap left a short orphan line (`... how the query ended. A line the parser`) — cosmetic.
- tests/live.rs:550-660 and tests/live_redis.rs:210-320 — `KillableProxy`, `ProxyRun`, `serve`, `pipe` are ~95 lines copied verbatim between two integration crates (only doc wording differs) — fix in one place via `tests/common/mod.rs`.

Not a defect: db `Slot` boxes `Connection`, kv does not — each compiles clean under clippy; no action.

VERDICT: accept

KANBAN-DONE A-03
