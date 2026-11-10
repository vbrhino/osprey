# P-27 — implement report (r2)

Round 2 works through the r1 reviews: test-coverage **rework** (5 findings), code-guidelines
accept (5 minor), architecture accept (2 notes).

## Changed

| File | What |
|---|---|
| `src/ai/runner.rs` | only file touched (+174 / −50) |

### Test-coverage findings (rework)

| Finding | Fix |
|---|---|
| cancel test never checked the process died | `cancel_kills_the_running_command` runs `sh -c 'sleep 0.5; touch <marker>'`, cancels, waits 900 ms, asserts the marker file was never written |
| same gap for the replaced request | `a_new_request_cancels_the_running_one` uses the same marker command for request 1 and asserts its marker is absent |
| timeout test checked the event, not the kill; nothing showed output resets the idle clock | `silence_for_the_idle_timeout_kills_the_command` now uses the marker command (300 ms budget) and asserts the marker is absent; new `output_resets_the_idle_timeout`: 300 ms budget, a command printing every 150 ms for ~600 ms → `Done` with `abcde` |
| "last 20 stderr lines" untested; `contains('3')` weak | renamed `a_non_zero_exit_fails_with_its_last_stderr_lines`: 25 numbered stderr lines, exit 3 → asserts `exit status 3`, `line 25` and `line 6` present, `line 5` absent |
| `notify` never asserted | new `every_event_wakes_the_ui`: `Arc<AtomicUsize>` counter, wakes ≥ number of events |

Also took the review's diagnostics note: `events_until_done` now panics with the `Failed` event
itself instead of a 10 s `recv_timeout` unwrap.

### Code-guidelines findings (minor)

- kill-and-send-`CANCELLED` written twice in `run` → one `cancel(request, &uplink) -> bool` helper;
  both arms are now `if let Some(…) = active.take() && !cancel(…) { break; }`.
- `complete_text`: `from_utf8_lossy(&pending[..taken])` + `drain` — one allocation per read instead
  of two on the streaming path.
- `read_stderr`: `read_until(b'\n')` + `from_utf8_lossy` — a non-UTF-8 byte no longer loses the rest
  of the stderr tail (r1 open point closed).
- `Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected)` and the `RecvTimeoutError` twin →
  `Err(_)`; `TryRecvError` import dropped.
- test `answer` collects `&str` instead of cloning each chunk.

### Architecture notes

- `IDLE_TIMEOUT` doc now states that anything written, to stdout or stderr, restarts the clock.
- `Request::kill` doc records the limit: only the direct child is killed.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished`, no warnings; `cargo test -q` → **378 passed, 0 failed, 3 ignored**
(9 runner tests; serially `--test-threads=1`: 9 passed in 5.7 s, no flakes over repeated runs, no
leftover `sleep` processes and no marker files left in the temp dir).

Every new/changed test was mutation-checked to fail when the behaviour it guards is removed:

| Mutation | Failing test |
|---|---|
| `cancel()` drops the request without `kill()` | `cancel_kills_the_running_command`, `a_new_request_cancels_the_running_one` |
| timeout path returns `Failed("timeout")` without `kill()` | `silence_for_the_idle_timeout_kills_the_command` |
| chunk no longer resets `last_output` | `output_resets_the_idle_timeout` (`the request failed: Failed { … "timeout" }`) |
| `keep_stderr` keeps the first 20 lines | `a_non_zero_exit_fails_with_its_last_stderr_lines` |
| `Uplink::send` no longer calls `notify` | `every_event_wakes_the_ui` (`0 wakes for 2 events`) |
| `complete_text` takes an incomplete character | `chunks_keep_their_order_and_split_characters_are_rejoined` (`a\u{FFFD}\u{FFFD} z` ≠ `aé z`) |

Committed on this branch: `573aae4 P-27: prove the kill in tests, keep the last 20 stderr lines,
one wake helper` (on top of `0b0f586`, r1). Not pushed.

## Left open

- The 300 s timeout is not exercised at its real length; the tests drive the same code through the
  private `spawn_with_idle_timeout` with a 300 ms budget (same seam as
  `db::worker::spawn_with_connect_timeout`).
- **Follow-up (outside this card):** a wrapper provider (`sh -c …`, a script around `claude`) leaves
  its grandchildren running when cancelled or timed out; they keep the pipes open until they exit.
  Killing a process group needs `libc`/`nix`, i.e. a `Cargo.toml` change — recorded on
  `Request::kill` and here, not reworked.
- A grandchild holding stdout/stderr open after the direct child exits ends the request on the
  200 ms `EXIT_DRAIN`; output past that window is dropped.
- `Shutdown` kills a running process without sending an event (the architecture fixes no event for
  it).
- Tests are `#[cfg(all(test, unix))]` per the card; the module still compiles on Windows.

KANBAN-DONE P-27
