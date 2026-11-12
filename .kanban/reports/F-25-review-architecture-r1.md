# F-25 review — architecture, round 1

fmt, clippy `-D warnings` and `cargo test -q` are clean. Diff touches only `kv/{memory,mod,protocol,worker}.rs`, `ui/app/{run,view,tests/redis}.rs`, `tests/live_redis.rs`. Threading holds: the analysis runs on the Redis worker thread, which owns the connection, and talks over `std::sync::mpsc` events. `cancel` is read before every SCAN round and every pipeline. `KEYS` is never sent. Largest key is covered by a unit test and a live test.

Findings (all non-blocking):

- src/ui/app/view.rs:231 and src/ui/app/run.rs:383 — branch on `Kind::Redis`. architecture.md ("Engines") says engine differences are methods on `Kind`/`Caps`, so "is this Redis" is never asked. A new `Caps` flag (e.g. `analyse`) would be the idiom. Only the engine's own code compares to `Kind::Redis` today, so this is the first UI-side comparison. Low impact: one engine has the feature.
- src/kv/memory.rs:211 — `table()` repeats `columns()` in src/kv/reply.rs:378 (same `(name, type_name)` to `ColumnMeta` mapping). Reuse it by making `reply::columns` `pub(super)`, or leave it.
- src/kv/worker.rs:698 — `report_sets` duplicates the ResultStarted/Rows send pair that `Execute` uses (worker.rs ~504). Minor; a shared helper would remove both copies.
- src/kv/worker.rs:630 — `std::collections::HashSet` is spelled out inline; import it at the top like the other `std::collections` uses.

VERDICT: accept

KANBAN-DONE F-25
