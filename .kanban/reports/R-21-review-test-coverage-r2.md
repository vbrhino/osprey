# R-21 review — test-coverage, round 2

Ran: fmt, clippy `-D warnings`, `cargo test -q` — green (891 passed).

## Round-1 findings

- Cache not tested (AC1) — fixed: `a_listed_prefix_is_cut_once_until_a_scan_answer_changes_it` counts cuts via the `cfg(test)` counter; would fail if the cache were bypassed. Weak spot: the last assert is `tree.cuts > 2` (not `== 3`), so a bug that recuts more than needed after an answer passes. Not a defect.
- Same-prefix answer — fixed enough: `request` refuses a Ready prefix, so the only same-key replacement is Failed→Loading→Ready, which is never cached. The existing test plus the cut-counter test cover the reachable cases.
- Open folder out of view — fixed: `an_open_folder_out_of_view_keeps_its_children` (asserts children drawn, no folders below).
- Mid-list scroll — fixed: contiguity and "view in the middle" asserts added to the key scroll test.
- `reset()` — fixed by removing the redundant clears (comment explains why); nothing left untested.
- **`.truncate()` / one-row key — NOT fixed.** src/ui/key_tree.rs (show_node, `Key` arm: `KIND_WIDTH`, `name_width`, `allocate_ui_with_layout`) — the constant-row-height guard grew into new layout code, still with no test: no test uses a long key name (grep for `repeat(`/long names finds none; all scroll-test keys are `keyNNN`). Mutation: drop `.truncate()` or the `allocate_ui_with_layout` width cap → every test still passes, while a long key then wraps/widens, row height ≠ measured `row`, and the skipped-rows spacer lands rows wrong. Add: a long list that includes a ~400-char key name (and a key with empty type), scroll to the bottom, assert the last key is reachable and the visible keys stay contiguous (or the long key draws as one row).

VERDICT: rework

KANBAN-DONE R-21
