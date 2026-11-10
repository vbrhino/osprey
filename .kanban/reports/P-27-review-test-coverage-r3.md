# P-27 review — test-coverage (r3)

Checked: `cargo fmt --check` and `cargo clippy --all-targets -D warnings` are clean. All 9 runner tests pass.

## r2 finding

- `src/ai/runner.rs:716` (`every_event_wakes_the_ui`), flaky because of the send-then-notify race: **fixed.** The test now polls up to 1 s for the counter to reach `events.len()` before it asserts. It passed 600 of 600 looped runs; before the fix it failed about 1 in 200 to 1 in 500. It still fails if `notify` is never called, because the count stays below the number of events after 1 s.

No new defect: the change is test-only, 6 lines.

VERDICT: accept
KANBAN-DONE P-27
