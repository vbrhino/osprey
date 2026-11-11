# R-07 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test --example perf_frames` 7/7 pass. Output format, `PERF_RUNS`/`PERF_ONLY`/`PERF_OUT`, exit-0 match `examples/perf_core.rs`.

Findings (non-blocking, taste):
- examples/perf_frames.rs:~427 — `names_of(names: &[&str])` parameter shadows fn `names` — mild readability only.
- examples/perf_frames.rs:~165 — `run` dispatches on `scenario.name` strings with an unreachable `other` arm; a fn pointer field in `Scenario` would remove it. Not a defect.

No `#[allow]`, no dead code, allocations only outside the timed `step()` loop.

VERDICT: accept
KANBAN-DONE R-07
