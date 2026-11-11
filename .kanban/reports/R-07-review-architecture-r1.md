# R-07 review — architecture (r1)

Checked: `git diff build...HEAD` = one file, `examples/perf_frames.rs` (+573). No other module, `Cargo.toml` or `lib.rs` touched. fmt + clippy `-D warnings` clean. Release run: 4.7 s total (< 2 min), exit 0, all four scenarios print `OVER` (report-only by design).

Findings:
- examples/perf_frames.rs:341 (`#[cfg(test)] mod tests`) — the tests never reach `cargo test`: `Cargo.toml` registers only `bench_ingest` with `test = true`, same as `perf_core` (R-04). Not this card's defect (`Cargo.toml` out of scope; same pattern as R-04). Note for the owner: add `[[example]] name = "perf_frames" test = true` in a follow-up if the tests should run.
- examples/perf_frames.rs:134 `run` dispatches on `scenario.name` strings with a catch-all error arm. Mirrors `perf_core`; acceptable, taste only.

No real defects in this facet: scope, public-API use, output format (`PERF_OUT`, `PERF_ONLY`, `PERF_RUNS`, 7 JSON keys, table on stderr, nearest-rank p95), budgets and frame counts match the card. No threading concerns (no DB thread, no channels). No over-engineering.

VERDICT: accept
KANBAN-DONE R-07
