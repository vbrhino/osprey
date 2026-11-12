# U-02 implement r2

Addresses the test-coverage review (r1). Only `src/ui/app/tests/layout.rs` changed.

## Changed
- Panel drag test now runs for both the left and the right panel (right: wrong salt/shared key would fail).
- Column drag test asserts the drag changed the width (`dragged < before - 10`).
- New test: after a column drag, a new result set (different column count) fills the window again; verified it fails when the `fit.base != widths` reset is removed.
- Window grows to the AC size 1800×1000.

## Not done
- No unit test for private `stretched` (brief: no tests of private helpers); its `max(1.0)` is covered via the grow test.
- No shrink-after-grow test (not in an AC).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (5 layout tests).

KANBAN-DONE U-02
