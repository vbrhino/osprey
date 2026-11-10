# P-27 — implement report (r1)

## Changed

| File | What |
|---|---|
| `src/ai/runner.rs` | the whole card: `AiCommand`, `AiEvent`, `AiHandle`, `spawn`, private `spawn_with_idle_timeout`, `Request`, reader/writer threads, `failure_message`, `#[cfg(all(test, unix))] mod tests` (7 tests) |

Nothing else touched; `Cargo.toml` unchanged, no new dependency.

## Design as built

- One AI thread owns the command loop: blocking `recv()` while idle, `recv_timeout(50 ms)`
  (`POLL`) while a request runs, so commands, process status (`try_wait`) and the idle timeout are
  all polled on the same thread.
- Per process: a stdin writer thread (prompt, then drop closes it — a command that never reads
  stdin cannot freeze the loop), a stdout reader thread and a stderr reader thread. Both readers
  share one internal `mpsc` channel (`ReaderMessage::{Chunk, Stderr}`), so its `Disconnected`
  means both are done.
- stdout is read in 8 KiB byte reads; a character a read cut in half stays in a pending buffer and
  is re-joined at the next read (`complete_text`); invalid bytes become U+FFFD.
- exit 0 → `Done`; non-zero → `Failed("exit status <code>: <last 20 stderr lines>")`; spawn error →
  `Failed("cannot start <program>: <error>")`; silence for `IDLE_TIMEOUT` (300 s) → kill +
  `Failed("timeout")`; `Cancel` → kill + `Failed("cancelled")`; a new `Run` cancels the running one
  first. After cancel the request's receiver is dropped, so later output is never sent.
- After the process exits, up to 200 ms (`EXIT_DRAIN`) is spent collecting what is still in the
  pipes, so the tail of the answer is not lost before `Done`.
- The prompt is never formatted, stored or logged; it moves into the writer thread.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `cargo test -q` → 376 passed, 0 failed, 3 ignored
(the 7 runner tests included; run 5× serially, no flakes, no leftover `sleep 30` processes).
Spot-check: breaking the char re-join (`complete_text`) makes
`chunks_keep_their_order_and_split_characters_are_rejoined` fail with `a\u{FFFD}\u{FFFD} z` ≠ `aé z`.

Committed on this branch: `0b0f586 P-27: AI runner streaming the configured command's answer`.

## Left open

- The 300 s timeout itself is not exercised at its real length; the test drives the same code
  through the private `spawn_with_idle_timeout` with a 300 ms budget (same pattern as
  `db::worker::spawn_with_connect_timeout`).
- A command that leaves a grandchild holding stdout/stderr open after it exits ends on the 200 ms
  drain rather than on EOF; output past that window is dropped.
- stderr is read as UTF-8 lines (`BufRead::lines`): a non-UTF-8 byte stops stderr collection for
  that request (stdout is lossy-tolerant, stderr is not).
- `Shutdown` kills a running process without sending an event (the UI that asked for it is going
  away); the architecture does not fix an event for it.
- Tests are `#[cfg(all(test, unix))]` per the card (`sh -c`, `printf`, `cat`); the module still
  compiles on Windows.

KANBAN-DONE P-27
