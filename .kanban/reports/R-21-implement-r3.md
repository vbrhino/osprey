# R-21 implement, rework round 3

## Changed
- `src/ui/key_tree.rs`: new test `long_and_typeless_keys_keep_the_rows_of_a_long_list_in_place` — 400 keys, every 7th with a ~400-char name, every 5th with an empty type; scrolls to the middle (rows contiguous, view left the top) and to the bottom (key399 reachable, rows contiguous).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (892 passed).

## Open
- Mutation check: removing `.truncate()` leaves the new test green. egui does not wrap labels inside this horizontal layout, so the row height stays `row` either way; `.truncate()` only affects the visual clipping, which the test cannot observe. The test still guards the row-height/spacer invariant for long and typeless keys.
- The `perf_frames` before/after tables were not re-run this round (no change to non-test code).

KANBAN-DONE R-21
