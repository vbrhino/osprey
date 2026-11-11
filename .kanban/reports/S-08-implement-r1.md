# S-08 implement r1

## Changed
- `src/es/health.rs` (new): `assess(health, allocation, nodes_stats: &Value) -> Health`; items Status, Nodes, Unassigned shards, Disk, Heap. Missing answer (`Value::Null`) → `n/a` item. Four table tests.
- `src/es/mod.rs`: `pub mod health`.
- `src/es/protocol.rs`: `EsCommand::Health`.
- `src/es/worker.rs`: three GETs (`/_cluster/health`, `/_cat/allocation?format=json&bytes=b`, `/_nodes/stats/jvm`) → `Event::Health`; failing call → `n/a`; all three failing or not connected → `Event::HealthFailed`. One worker test.
- `tests/live_es.rs`: `health_has_status_disk_and_heap`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1022 passed).
Live on 19200: `cargo test --test live_es -- --ignored` → 7 passed.

## Open
Nothing.

KANBAN-DONE S-08
