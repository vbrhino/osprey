# F-05 implement r1

## Changed
- `diagnostics/elasticsearch/{shards,allocation-explain,indices,nodes}.es` — new scripts (shards with state, explain, indices + settings/refresh + stats, nodes with heap/disk).
- `src/diag/mod.rs` — bundled the four scripts; library test lists them.
- `src/es/reply.rs` — `no_unassigned_shards` (pub(crate)): 400 "no unassigned shards" on allocation explain → one-row `message` set; unit test.
- `src/es/worker.rs` — `execute` uses it before `success_json`.
- `tests/live_es.rs` — all diagnostics run on a read-only profile against 19200.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.
`live_es` on 127.0.0.1:19200 — 9 passed.

## Open
- `src/es/worker.rs` is outside the stated boundaries; the 400 handling needs it.

KANBAN-DONE F-05
