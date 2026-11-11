# R-21 review — test-coverage, round 3

Delta since round 2: one commit (862ec1e), one new test, no production change.

## Round-2 finding

- Long/typeless keys untested — fixed: `long_and_typeless_keys_keep_the_rows_of_a_long_list_in_place` mixes 400-char names (every 7th) and empty types (every 5th) in a 400-key list, then asserts contiguous rows mid-list, last key (399) reachable at the bottom and contiguous rows there. Passes.
- Mutation check (scratch copy, project untouched): removing `.truncate()`, and removing the width cap with `.wrap()`, both still pass. Reason: inside `ui.horizontal` egui does not wrap labels, so these mutations do not change the row height; they are effectively equivalent, not a hole in the test. The test would fail on a real height change (e.g. a second row per long key). No new defect.

fmt/clippy unchanged (test-only commit); target test passes.

VERDICT: accept

KANBAN-DONE R-21
