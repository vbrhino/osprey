# A-12 implement r3

## Changed (`src/model/cell.rs`, review r1 rework)
- `write_float`: doc threshold fixed (1e16 up / below 1e-4); `.0` strip checks `out[start..]` only.
- Tests: binary compared against the full independent expected hex (tail covered); float boundaries (1e15/1e16, 1e-4/1e-5, -1e300, f32 0.1); whole float appended after text ending in `.0`; removed `numeric_at_money_maximum_is_exact` (existing Numeric behaviour, out of scope).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Open
- Money via driver f64 is not rounded: shortest round-trip already gives the 4 decimals for |x| < 9×10^11; rounding would corrupt real floats sharing the F64 path. Money 100 renders `100`, not `100.0000` (indistinguishable from float).
- Review item 5: no display cut exists in `src/ui/grid.rs` (egui clips by width); not added, out of the criteria.

KANBAN-DONE A-12
