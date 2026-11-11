# F-04 review — architecture (r1)

Checked `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` are clean.

Findings:
- src/engine/mod.rs:112-113 — doc comment is one over-long line (~130 chars) — wrap it. Taste, not a defect.
- src/kv/reply.rs:15-17 — same: the `shape` doc has one overlong line — wrap it. Taste.
- src/engine/mod.rs, src/kv/worker.rs, src/diag/mod.rs — touched beyond the card's named files. Each change is required for the card to work:
  - `diag/mod.rs` registers the four bundled scripts.
  - The `#`-comment skip in the read-only gate and in the worker is needed so the `#` headers pass without the override.
  - The gate (`trim`) and the worker (`trim_start`) agree on what counts as a comment.
  - No new abstractions, traits or generics; no `Cargo.toml`, `lib.rs` or `mod.rs` changes.
  - Not a finding; noted for the overseer.
- Threading rules untouched (shaping stays pure in `reply.rs`).

VERDICT: accept

KANBAN-DONE F-04
