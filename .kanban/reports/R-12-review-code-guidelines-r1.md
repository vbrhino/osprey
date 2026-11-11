# R-12 review — code-guidelines, round 1

fmt, clippy `-D warnings`, tests: green. `grep -rn misrouted src`: empty.

Findings:

- src/ui/link.rs:~64 (`Backend::connect`) — a failed `send` of `Connect` is discarded (`let _ =`) and the method returns `Ok(())`. The old path (`send_to`/`send_kv`) ran `thread_stopped` on a closed channel; now a stopped thread at connect leaves the session on Connecting with no visible failure. Same class of defect the card exists to remove. Return the send failure (or a bool/Result like `execute`) and fail the link in `open_connection`.
- src/ui/app/connection.rs:~173 / `connect_failed` — a bad Redis index now calls `open_link` (spawns a worker thread) then `close_link` drops it. Previously the config was validated before any thread started. Wasted thread + channel per refused click; the test assertion "a profile that cannot connect gets no thread" was weakened to match. Prefer validating before spawn (e.g. `Backend` constructor/`prepare` step) or at least note it.
- src/ui/app/connection.rs:~314 (`fail_unsupported`) — `let Unsupported(message) = Unsupported(format!(..));` wraps and immediately unwraps; dead ceremony. Use `let message = format!(..)`. Then `Unsupported` is only produced by `Backend::connect`, where its doc ("is not available on <engine>") does not match its content (a config error text). Fix the doc or rename.
- src/ui/link.rs `Backend::connect(&self, cfg: &ConnConfig)` — the Sql arm does `cfg.clone()`, while `open_connection` owns `cfg` and never uses it afterwards. Take `ConnConfig` by value; drops a clone of a struct with strings.
- src/ui/app/tests/redis.rs:~489 — `drop(workers.last());` drops an `Option<&_>`; no-op. Remove it.
- src/ui/link.rs `Backend::execute` — returns `bool` ("false when the thread has stopped"); `Result<(), Stopped>` or at least a consistent shape with `connect` would read better. Taste only.

VERDICT: rework

KANBAN-DONE R-12
