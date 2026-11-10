# P-27 — implement report (r3)

Round 3 answers the test-coverage r2 review (verdict **rework**): one new defect, the wake test
added in r2 was flaky. Architecture and code-guidelines had already accepted r2; nothing else was
raised.

## Changed

| File | What |
|---|---|
| `src/ai/runner.rs` | `every_event_wakes_the_ui` only (+6 / −1); no production code change |

**Defect:** `Uplink::send` sends the event and calls `notify` afterwards, so the wake for the last
event can still be on its way when the test reads that event and asserts. The r2 test therefore
failed at random (`one wake per event: 1 wakes for 2 events`).

**Fix:** after `events_until_done`, poll the counter in 10 ms steps until it reaches
`events.len()`, bounded by 1 s, then assert. The comment on the test says why. The check stays
real: if `notify` is never called the counter stays at 0 and the test fails.

```rust
let events = events_until_done(&ai);
let deadline = Instant::now() + Duration::from_secs(1);
while woken.load(Ordering::Relaxed) < events.len() && Instant::now() < deadline {
    std::thread::sleep(Duration::from_millis(10));
}
```

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished`, no warnings; `cargo test -q` → **378 passed, 0 failed, 3 ignored**
(9 runner tests).

Flakiness, measured against the test binary directly:

| Loop | Runs | Failures |
|---|---|---|
| `every_event_wakes_the_ui` alone | 120 | 0 |
| all 9 `ai::runner` tests, parallel (as CI runs them) | 30 | 0 |

Still catches the bug it guards: with `(self.notify)();` removed from `Uplink::send`, the test
fails with `one wake per event: 0 wakes for 2 events`.

Committed on this branch: `c8498ca P-27: let the last wake land before the notify test asserts`
(on top of `573aae4` r2 and `0b0f586` r1). Not pushed.

## Left open (unchanged from r2)

- The 300 s idle timeout is not exercised at its real length; the tests drive the same code through
  the private `spawn_with_idle_timeout` with a 300 ms budget.
- **Follow-up (outside this card):** a wrapper provider (`sh -c …`, a script around `claude`) leaves
  its grandchildren running when cancelled or timed out; killing a process group needs
  `libc`/`nix`, i.e. a `Cargo.toml` change. Recorded on `Request::kill`.
- A grandchild holding stdout/stderr open after the direct child exits ends the request on the
  200 ms `EXIT_DRAIN`; output past that window is dropped.
- `Shutdown` kills a running process without sending an event.
- Tests are `#[cfg(all(test, unix))]` per the card; the module still compiles on Windows.
- The kill and idle tests are timing-based (marker written at 0.5 s and checked ~1 s later; 150 ms
  output gaps against a 300 ms budget). The r2 review accepted those margins; on a heavily loaded
  machine they could in principle slip.

KANBAN-DONE P-27
