# T-09 review — architecture (r1)

Checked: `git diff build...HEAD` touches only `examples/perf_frames.rs` and `src/ui/app.rs` (scope held). `fmt`, `clippy -D warnings` and `cargo test --example perf_frames` pass. `with_spawners` is a thin `#[doc(hidden)]` wrapper over `with_worker` as the card names it. Fake handles use `std::sync::mpsc`, no real thread, network or file; the store is in-memory. The baseline lines for the 3 scenarios are in `~/Agent/ce/mssql-ui/perf/baseline-2026-11-11.jsonl`.

Findings:
- examples/perf_frames.rs (`app_chunk`) — one-line wrapper around `wide_set(rows, APP_COLUMNS)` with a single purpose — an extra indirection nobody needs; call `wide_set` directly. Nit, not a defect.

No defects in this facet. All 3 scenarios are under 16 ms p95 (0.17–0.59 ms), so nothing to report as over budget. Those numbers are very low for the load; that is a test-quality question, not an architecture one.

VERDICT: accept
KANBAN-DONE T-09
