# P-27 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all green. No `#[allow]`, no dead code.

Findings (all minor, none blocking):

- src/ai/runner.rs:~275-300 (`run`) — the kill-and-send-`CANCELLED` block is written out twice (`Cancel` arm and the replace-previous part of `Run`) — a small helper, e.g. `cancel(request, &uplink) -> bool`, would remove the duplication.
- src/ai/runner.rs:~395 (`complete_text`) — `pending.drain(..taken).collect::<Vec<u8>>()` then `from_utf8_lossy(..).into_owned()` allocates twice per read on the streaming hot path. For the valid prefix, `String::from_utf8` on the drained bytes (or `from_utf8_lossy(&pending[..taken])` followed by `pending.drain(..taken)`) needs one allocation.
- src/ai/runner.rs:~383 (`read_stderr`) — `BufReader::lines()` stops at the first non-UTF-8 line, so the stderr tail is lost from then on. `read_until(b'\n')` plus `from_utf8_lossy` keeps it. Edge case.
- src/ai/runner.rs:~167, ~211 — `Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected)` and the same for `RecvTimeoutError` can be `Err(_)`; clippy does not flag it.
- src/ai/runner.rs:~480 (`answer` in tests) — `text.clone()` per chunk; collecting `&str` (`Some(text.as_str())`) avoids it.

VERDICT: accept

KANBAN-DONE P-27
