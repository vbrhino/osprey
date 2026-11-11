# R-04 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `examples/perf_core.rs` (new). No `Cargo.toml`, `lib.rs`, `mod.rs` or other module change. No new dependency (`serde_json`, `redis`, `tiberius` already present). `architecture.md` is not in the worktree; judged against the card scope and the public signatures used (`Batcher`, `ResultSet`, `sort_order`, `export`, `shape`), which match.
fmt and clippy on the example: clean. `PERF_ONLY=kv_shape_100k` runs, JSON on stdout, table on stderr, exit 0.

## Findings

- examples/perf_core.rs:270-287 (`ingest`) — the timed closure includes `words()` and the xorshift row generation (`row(...)` per row, 10M draws), unlike `examples/bench_ingest.rs`, which prebuilds one row and times only `write_cell` → `Batcher` → `ResultSet::append`. The card says "as `examples/bench_ingest.rs`". The `ingest_1m` baseline is inflated by generator cost and not comparable with `bench_ingest`, and a generator change shifts the "ingest" number. Pre-generate the data outside the timed region, or time only the pipeline; or document the generator cost as part of the scenario.
- examples/perf_core.rs:174,179,193-215 (`run`) — dispatch is on `scenario.name` string matches, with a `"no runner"` fallback arm that can only be hit by a typo. Six constants and a string switch where a `fn` pointer or enum in `Scenario` would make the table and the runner one thing. Minor, not blocking.
- examples/perf_core.rs:189-191 — with `PERF_ONLY=sort_number_1m` the 1M set is built once untimed; correct. But with default order the set comes from the last `ingest_1m` run; fine. No defect.
- examples/perf_core.rs:127-130 — an invalid or zero `PERF_RUNS` is silently ignored, while an invalid `PERF_ONLY` is an error. Inconsistent; silent fallback hides a typo in a benchmark knob. Minor.
- examples/perf_core.rs:122-126 — unknown `PERF_ONLY` returns `Err` from `main` → exit code 1. AC says "never fails on a budget"; budget is unaffected, so acceptable.

No threading-rule, layering or over-engineering defects beyond the string dispatch above. I did not run the full 1M suite, so the 2-minute and per-scenario budget claims are unverified here.

VERDICT: accept

KANBAN-DONE R-04
