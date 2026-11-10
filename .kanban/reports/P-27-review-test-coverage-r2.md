# P-27 review — test-coverage (r2)

Checked: `cargo fmt --check` and `cargo clippy --all-targets -D warnings` are clean. All 9 runner tests pass in a normal run.

## r1 findings

- Cancel kills the process (`cancel_kills_the_running_command`): **fixed.** The command's marker is written after 0.5 s and the test checks it 0.9 s after the event, so the test fails if `kill` is removed.
- A new request kills the old one (`a_new_request_cancels_the_running_one`): **fixed**, with the same marker check.
- Idle timeout kills the process, and output resets the clock: **fixed.** The marker covers the kill. `output_resets_the_idle_timeout` uses 150 ms gaps against a 300 ms budget over about 0.6 s, so it fails if the reset is removed.
- Last 20 stderr lines: **fixed.** With 25 lines, the test checks for `exit status 3`, checks that `line 6` and `line 25` are present and `line 5` absent. This catches a first-20 bug, keep-all, and an off-by-one either way.
- `notify` after every event: the test was added, but it **introduces a new defect**. See below.

## New defect

- `src/ai/runner.rs:716` (`every_event_wakes_the_ui`) — the test is flaky. `Uplink::send` (`:104`) sends the event first and calls `notify` after. The test reads the counter as soon as it receives `Done`, so the wake for `Done` may not have happened yet. Reproduced: it failed with `one wake per event: 1 wakes for 2 events` at run 497, and 1 time in 200 in an earlier loop. A flaky test erodes trust in the suite and blocks CI at random.
  - Fix: before asserting, wait briefly for the counter to reach `events.len()`, e.g. poll for up to 1 s. A test that fails when `notify` is never called stays a real check.

VERDICT: rework
KANBAN-DONE P-27
