# F-25 implement r1

## Changed
- `src/kv/memory.rs` (new): `KeyUsage`, `DEFAULT_SAMPLE` (10 000), `report(usages, keyspace) -> Vec<ResultSet>`: summary (sample size, extrapolation note), memory per type, top 20 keys, top 20 namespaces, top 20 keys without TTL. Unit tests.
- `src/kv/mod.rs`: `pub mod memory`.
- `src/kv/protocol.rs`: `KvCommand::Analyse { query_id, sample }`.
- `src/kv/worker.rs`: `analyse` (SCAN COUNT 1000 without MATCH, DBSIZE, pipelined TYPE/MEMORY USAGE/TTL in chunks of 100, 2 ms pause, cancel flag read per round and per chunk; never KEYS), results sent as ResultStarted/Rows/QueryDone; failure/cancel as QueryFailed.
- `src/ui/app/run.rs`: `App::analyse`; `src/ui/app/view.rs`: "Analyse" button in the connection bar of Redis connections.
- `tests/live_redis.rs`: largest key ranks first; cancelled analysis reports "cancelled".
- `src/ui/app/tests/redis.rs`: Analyse reaches the Redis thread with the default sample.

## Notes
- architecture.md has no signatures for Analyse; the public items above are my design.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1192 unit tests pass).
Live (port 16379): `--test live_redis -- --ignored analysis`: 2 passed.

## Open
- Nothing.

KANBAN-DONE F-25
