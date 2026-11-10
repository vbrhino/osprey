# P-33 review — architecture (r1)

Diff `build...HEAD`: `src/db/worker.rs` (doc comment on `STATISTICS_XML_ON` only), `tests/live.rs` (two statements gain `WHERE`).

- Scope: only the files the card names; no `Cargo.toml`, `lib.rs`/`mod.rs`, or other module touched. No public signature changed.
- Threading: no code change on the DB thread, channels or UI.
- Over-engineering: none; no new abstractions.
- `cargo fmt --check` passes.
- Not an architecture defect: the worker's `Plans::Actual` path is unchanged. The fix is test-side (the server plans no bare constant SELECT), documented on the constant. Whether that satisfies the card's behaviour is for the functional facet.

No actionable findings.

VERDICT: accept

KANBAN-DONE P-33
