# T-02 review — architecture, round 1

Checked `git diff build...HEAD`: only `src/ui/complete.rs` and `examples/perf_core.rs` change. fmt, clippy `-D warnings` and `cargo test -q` are clean (1227 passed).

- Public signatures (`complete`, `identifier_at`, `Candidate`) are unchanged and match `architecture.md`.
- No other module, `Cargo.toml` or `lib.rs`/`mod.rs` is touched.
- `perf_core.rs` is the R-04 file, so the new scenario is in scope.
- `Needle` is private, with no new trait or generic. It is the minimum needed for the ASCII fast path.
- The early stop keeps the `sort_by_key` order. Columns come first, then objects, then keywords, so the first `limit` prefix matches survive.
- No threading, channel or UI-blocking code is touched.

Findings:
- none actionable.

VERDICT: accept
KANBAN-DONE T-02
