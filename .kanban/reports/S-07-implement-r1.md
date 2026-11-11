# S-07 implement r1

## Changed
- `src/kv/health.rs` (new): `read(&mut redis::Connection)` runs `INFO`; pure `assess(&str) -> Health`. Items: Memory (maxmemory 0 = no limit; >80 % warn, >95 % bad), Fragmentation, Clients, Blocked clients (>0 warn), Uptime, Persistence (rdb err / aof err when aof_enabled → bad), Keys (`dbN:keys=`), Evicted keys, Role. Missing field → Unknown item. 6 table tests.
- `src/kv/protocol.rs`: `KvCommand::Health`.
- `src/kv/worker.rs`: handles Health outside the gate → `Event::Health` / `Event::HealthFailed`; unit test for not-connected.
- `src/kv/mod.rs`: `pub mod health`.
- `tests/live_redis.rs`: live test (read-only profile) asserts Memory, Clients, Uptime, Persistence, Keys are readable.
- Outside the listed boundaries: `src/ui/app/tests/redis.rs` — one match arm `KvCommand::Health` (exhaustive match, otherwise no compile).

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1017 passed).
- Live on 127.0.0.1:16379: `health_reports_memory_clients_uptime_persistence_and_keys` ok.

## Open
- None. UI wiring is S-10.

KANBAN-DONE S-07
