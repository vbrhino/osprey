# Y-35 review — architecture, round 2

Checked: `git diff build...HEAD`; fmt, clippy `-D warnings` and `cargo test -q` green (1913 unit tests pass).

## Round-1 findings
1. Count clamp — fixed. `worker.rs` `walk` calls `ask.count()` for all three walks.
2. 64 × count requests for partitioned topics — bounded. `messages::MAX_PARTITIONS = 64` is documented. Not a defect (advisory in round 1).
3. architecture.md not updated — unchanged. It is a doc gap outside the code diff and was advisory. Update it when the card closes.
4. Per-frame grep cost — fixed. `messages::Filter::rows` searches once per grep or list change. `topic_view` reads the cached `kept` rows. Tests cover a streaming list and a replaced window.

## New defects from the fixes
None. No change touches files outside the card's scope.

VERDICT: accept

KANBAN-DONE Y-35
