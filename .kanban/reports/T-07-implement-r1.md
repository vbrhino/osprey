# T-07 implement r1
## Changed
- `src/engine/mod.rs`: added `Handle<C>` {commands, events, cancel} and `pub(crate) Uplink` (+ `send`).
- `src/db/worker.rs`, `src/kv/worker.rs`, `src/es/worker.rs`: removed their own handle and `Uplink` structs; `WorkerHandle`/`KvHandle`/`EsHandle` are now aliases of `Handle<..>`; import `engine::{Handle, Uplink}`.
- No test edits.
## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1297 unit passed).
Live suites live (70), live_redis (27), live_es (13) — green.
## Open
- `ai/runner.rs` still has its own `Uplink` (AiEvent, no cancel flag) and `AiHandle`; outside the card's boundaries and a different event type, so left alone. "one Uplink / one handle" holds for the three data engines only.

KANBAN-DONE T-07
