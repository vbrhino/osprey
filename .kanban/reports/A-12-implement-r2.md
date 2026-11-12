# A-12 implement r2

## Changed
- `src/model/cell.rs` (from r1, commit 5b1508e): varbinary kept in full; floats via shortest round-trip (`1e300` → `1e300`); tests for both.
- `src/model/cell.rs` (r2): test `money_from_the_driver_prints_its_four_decimals` — driver f64 `123456789.1234` renders exactly (also `0.0001`, `-19.9999`). No code change needed: shortest round-trip already yields the 4 decimals.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Open
- Money beyond |x| ≥ 9×10^11 stays inexact (tiberius decodes to f64); accepted in the narrowed criterion.

KANBAN-DONE A-12
