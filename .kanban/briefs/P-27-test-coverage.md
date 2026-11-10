# Review brief P-27 — facet: test-coverage

You review ONE facet of card P-27. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the app to run my AI command (e.g. `claude -p` or `qwen`) with the prompt on stdin and show its answer as it streams, so that any AI setup works and the UI never waits.

## Scope

- `src/ai/runner.rs`: `AiCommand`, `AiEvent`, `AiHandle`, `spawn`, tests

## Out of scope

- choosing the provider (the app)

## Acceptance criteria

- [ ] the program is spawned directly with its args (`std::process::Command`, never through a shell); stdin gets the prompt then closes; stdout is read in chunks and sent as `Chunk` (UTF-8, split chunks re-joined at char boundaries)
- [ ] exit 0 → `Done`; non-zero → `Failed` with the last 20 stderr lines; spawn error (e.g. not found) → `Failed("cannot start <program>: <error>")`
- [ ] no output for 300 s → the process is killed and `Failed("timeout")`
- [ ] `Cancel` kills the running process; its later output is not sent; `Failed("cancelled")`
- [ ] a new `Run` while one runs cancels the old one first
- [ ] tests use `sh -c` / `printf` / `cat` programs from the test (Unix only, `#[cfg(unix)]`): echo of stdin, non-zero exit with stderr, cancel of `sleep 30` within 1 s, chunk order


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
