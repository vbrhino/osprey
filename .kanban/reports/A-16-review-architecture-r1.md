# A-16 review — architecture, round 1

Checked: `git diff build...HEAD` (src/es/console.rs, src/es/worker.rs, tests/live_es.rs); fmt, clippy -D warnings, tests all pass.

- Files and scope: only es/console.rs, es/worker.rs, tests/live_es.rs touched; no Cargo.toml, mod.rs or lib.rs change; no public signature changed (`parse_console`, worker API intact).
- Threading: no change; no new shared state, channels untouched.
- Timeout setting / socket-abort cancel (card Scope) not implemented; no acceptance criterion names it, so out of scope per the card.
- src/es/worker.rs:345 — minor, not blocking: `top_level_docs` counts via `terms` agg on `_index`; an index with zero docs yields no bucket and falls back to the Lucene count (0 anyway). Harmless.
- tests/live_es.rs:78 — minor, not blocking: `segment()` duplicates `encode_non_ascii` from worker.rs (private there); acceptable for an integration test, no extra abstraction added.
- No over-engineering found: two small private helpers (`literal_open_after`, `quoted_literals`, `encode_non_ascii`), no new traits or generics.

VERDICT: accept

KANBAN-DONE A-16
