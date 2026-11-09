# M-08 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/worker.rs` (execute + private helpers) and `tests/live.rs`. No `Cargo.toml`/`lib.rs`/`mod.rs`/protocol change; command loop untouched; public signatures unchanged. DB thread owns the client, channels stay `std::sync::mpsc`, UI never blocks. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass (live tests ignored, not run).

## Findings

- `src/db/worker.rs:215` / `src/db/worker.rs:321` — the `Batcher` outlives its batch: `run_batch` returns at the end of the stream without flushing, so the tail (< 2 000 rows, and any rows younger than 50 ms) of a batch's last set is only sent when the *next* batch's first `Metadata` arrives, or after the whole script (`execute`'s final flush). `SELECT TOP 10 … GO WAITFOR DELAY '00:01:00'` or `… GO UPDATE big_table …` keeps those 10 rows off screen until the later batch finishes. Violates the AC "the rest is flushed at the end of each set" (a set ends no later than its batch) and the data-flow goal "first rows reach the screen fast". Fix: flush and send the batcher at the end of `run_batch` (and on its error path), so the batcher is local to `run_batch`.
- `src/db/worker.rs:255-263` — follows from the above: carrying `&mut Option<Batcher>` and `&mut usize` across batches (7-parameter `run_batch`, `set_index` advanced only when a previous batcher exists) is state threading the spec does not need. With a per-batch batcher, `run_batch` needs only a running "next set index" counter; `execute`'s trailing flush then shrinks to nothing. Not a separate defect; resolve together with the first finding.

VERDICT: rework
KANBAN-DONE M-08
