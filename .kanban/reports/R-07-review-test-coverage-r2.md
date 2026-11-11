# R-07 review — test-coverage (round 2)

Round-1 findings:

1. NOT FIXED — Cargo.toml:28-31: no `[[example]] name = "perf_frames" test = true`; only `bench_ingest` is opted in. `cargo test -q` still runs none of the perf_frames tests (the diff touches only examples/perf_frames.rs); `cargo test --example perf_frames` runs 10 tests, all pass. Every guard is dead in the normal test run. If the card scope (only `examples/perf_frames.rs`) forbids the Cargo.toml edit, the overseer must widen the scope or accept that the tests are opt-in only.
2. Fixed (commit 3d7774b): env parsing tests, scenario table pin, failure-path test added; 10 tests pass with `--example`.

No new defect seen in the added tests.

VERDICT: rework

KANBAN-DONE R-07
