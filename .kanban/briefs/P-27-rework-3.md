# P-27 — AI runner: the configured command on its own thread

You implement card P-27 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-27-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ai/runner.rs` as in `.kanban/architecture.md`.

## Constraints
- One thread owns the command loop; a reader thread per process forwards stdout chunks through an
  internal channel; poll with `recv_timeout(50 ms)` for commands and child status.
- Never log the prompt.

## Boundaries
Only `src/ai/runner.rs`.

## Acceptance criteria
- [ ] the program is spawned directly with its args (`std::process::Command`, never through a shell); stdin gets the prompt then closes; stdout is read in chunks and sent as `Chunk` (UTF-8, split chunks re-joined at char boundaries)
- [ ] exit 0 → `Done`; non-zero → `Failed` with the last 20 stderr lines; spawn error (e.g. not found) → `Failed("cannot start <program>: <error>")`
- [ ] no output for 300 s → the process is killed and `Failed("timeout")`
- [ ] `Cancel` kills the running process; its later output is not sent; `Failed("cancelled")`
- [ ] a new `Run` while one runs cancels the old one first
- [ ] tests use `sh -c` / `printf` / `cat` programs from the test (Unix only, `#[cfg(unix)]`): echo of stdin, non-zero exit with stderr, cancel of `sleep 30` within 1 s, chunk order

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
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



