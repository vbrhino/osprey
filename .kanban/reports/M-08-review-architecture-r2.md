# M-08 review — architecture (r2)

Scope: `git diff build...HEAD` touches only `src/db/worker.rs` (execute + private helpers, one unit test) and `tests/live.rs`. No `Cargo.toml`/`lib.rs`/`mod.rs`/protocol change; command loop untouched; public signatures unchanged. DB thread owns the client, `std::sync::mpsc` only, UI never blocks. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass (80 unit tests; live tests ignored, not run).

r1 findings:
- Set tail held until a later batch — resolved: `run_batch` owns the open set and flushes it after the stream ends, on success and on error (`src/db/worker.rs:290-293`).
- `&mut Option<Batcher>` threaded across batches — resolved: only `set_index` crosses batches; `execute`'s trailing flush is gone.

## Findings

None.

VERDICT: accept
KANBAN-DONE M-08
