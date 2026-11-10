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


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# P-27 review — test-coverage (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -D warnings` clean; 7 runner tests pass (0.74 s).

## Findings

- `src/ai/runner.rs:568` (`cancel_kills_the_running_command`) — never checks that the process died. If `request.kill()` were removed, `active.take()` drops the `Request` and `Failed("cancelled")` still arrives at once, so the test passes while `sleep 30` keeps running. The AC says "Cancel kills the running process", and the test name claims it. Fix: have the child report its own death, e.g. `sh -c 'sleep 0.5; touch $MARK'` (or write `$$` to a file and check `kill -0`), cancel it, wait 1 s, then assert the marker is missing.
- `src/ai/runner.rs:584` (`a_new_request_cancels_the_running_one`) — same gap for the replaced request: nothing shows request 1's process is killed. The same marker check covers it.
- `src/ai/runner.rs:554` (`silence_for_the_idle_timeout_kills_the_command`) — the event is checked but the kill is not (same gap as above). The test also misses the edge that matters: output has to reset the idle clock. If `last_output = Instant::now()` (`:169`/`:173`) were dropped, every request longer than 300 s would time out, even one that keeps streaming, and no test would fail. Add: idle budget 300 ms, a command that prints every 150 ms for about 1 s, expect `Done` with the full answer.
- `src/ai/runner.rs:534` (`a_non_zero_exit_fails_with_its_stderr`) — writes one stderr line, so the AC's "last 20 stderr lines" is untested. Keeping the first 20, keeping all lines, or an off-by-one in `keep_stderr` (`:214`) would all pass. Add: print 25 numbered lines to stderr and exit 1, then assert lines 6..25 are present and line 5 is absent. `message.contains('3')` is also weak, because any `3` in the stderr text satisfies it. Assert `exit status 3` instead.
- `src/ai/runner.rs:75` (`spawn`'s `notify`) — every test passes `|| {}`, so "notify after every event" is untested. If `Uplink::send` (`:104`) stopped calling `notify`, the UI would never wake up, and nothing would fail. Add one test that counts calls with an `Arc<AtomicUsize>` and asserts the count is at least the number of events received.

## Not raised (judged minor or outside the ACs)

- The EOF flush of a truncated trailing character (`:377`), `Cancel` while idle, and `Shutdown`/drop are untested. None of them is an AC.
- `events_until_done` waits only for `Done`. An unexpected `Failed` shows up as a 10 s `recv_timeout` unwrap panic rather than as the event itself. This is a diagnostics issue only.



