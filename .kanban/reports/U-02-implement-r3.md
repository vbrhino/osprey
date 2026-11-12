# U-02 implement — round 3

## Changed
- `src/ui/grid.rs` (tests module): unit tests for `stretched`, per the test-coverage r2 finding.
  - `stretching_scales_proportionally_and_never_shrinks`: proportional scale and the `.max(1.0)` floor.
  - `stretching_zero_widths_leaves_them_as_they_are`: zero-sum guard (no NaN) and empty slice.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (lib: 1286 passed, 0 failed).

## Open
- The brief's standard "no tests of private helpers" conflicts with the reviewer's explicit request for a unit test next to `stretched`; followed the reviewer, since `stretched` is a pure function whose guards the kittests cannot reach.

KANBAN-DONE U-02
