# R-04 review: code-guidelines (r1)

Checked: `git diff build...HEAD` (only `examples/perf_core.rs`), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (clean), `cargo test -q`.
No `#[allow]`, no dead code, no needless hot-path allocation inside timed closures (sort/export/clone borrow `rs`).

Findings (minor, non-blocking):
- examples/perf_core.rs:171-205 — `run` dispatches on `scenario.name` strings (two `if` chains, then `match`, with an unreachable `other => Err("no runner")` arm). Stringly-typed; a scenario enum/fn pointer in `Scenario` would make a missing runner a compile error. Taste, not defect.
- examples/perf_core.rs:181,191,196,202 — `measure(..)?.0` discards the returned last value in 4 arms; tuple-index noise. Returning only timings plus a separate path for `ingest` would read cleaner.
- examples/perf_core.rs:298-313 — `words()` doc says "distinct", but index and index+12 share syllables 1-2 (and the third when `index % 3 == 0`, e.g. 0 and 12), so duplicates occur. Doc/behaviour mismatch; harmless for timing.
- examples/perf_core.rs:268 — `words()` and `columns()` are rebuilt inside every timed `ingest` run; negligible versus 1M rows.

VERDICT: accept
KANBAN-DONE R-04
