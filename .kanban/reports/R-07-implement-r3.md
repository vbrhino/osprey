# R-07 implement r3

## Changed
- Nothing. Working tree clean; last commit is the r2 one.

## Open
- The only open finding is registering `perf_frames` with `test = true` in `Cargo.toml` (`[[example]] name = "perf_frames"` / `test = true`).
- The brief forbids it twice ("do not edit `Cargo.toml`", "Boundaries: Only `examples/perf_frames.rs`"). The test-coverage review itself says the overseer must widen scope or accept opt-in tests.
- Verification as of r2: fmt + clippy + `cargo test -q` green; `cargo test --example perf_frames` 10 passed.

Decision needed from the overseer: either allow the `Cargo.toml` edit (2 lines), or accept that the tests run only with `cargo test --example perf_frames`.

KANBAN-BLOCKED R-07: finding needs a Cargo.toml edit, which the brief forbids; overseer must widen scope or accept.
