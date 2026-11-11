# R-12 — Backend verbs; a misrouted command fails the tab

You implement card R-12 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-12-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
One place (`ui/link.rs`) that knows how to talk to each engine; the app calls verbs.

## Constraints
- `src/ui/app.rs` is the struct, constructors, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai,sort}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing.
- Interface: `Backend` in the section `Engines, Elasticsearch, test suites` of `.kanban/architecture.md` (without `Es`).

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash (that call can hang).

## Boundaries
`src/ui/link.rs`, `src/ui/app.rs`, `src/ui/app/**`.

## Acceptance criteria
- [ ] `open_connection`, `send_run`, `disconnect_link` and `on_exit` contain no `match` on `Backend`/`Kind`
- [ ] `Backend::connect(cfg)` builds the engine's config; for Redis a bad database index becomes the engine's `ConnectFailed` (as today, tested)
- [ ] every former `misrouted(..)` call site fails the tab (or the request) with `Unsupported("<what> is not available on <Kind::display>")` shown in the tab status; tested for Explain on a Redis tab
- [ ] `grep -rn misrouted src` is empty; all other tests unchanged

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

### code-guidelines
# R-12 review — code-guidelines, round 1

fmt, clippy `-D warnings`, tests: green. `grep -rn misrouted src`: empty.

Findings:

- src/ui/link.rs:~64 (`Backend::connect`) — a failed `send` of `Connect` is discarded (`let _ =`) and the method returns `Ok(())`. The old path (`send_to`/`send_kv`) ran `thread_stopped` on a closed channel; now a stopped thread at connect leaves the session on Connecting with no visible failure. Same class of defect the card exists to remove. Return the send failure (or a bool/Result like `execute`) and fail the link in `open_connection`.
- src/ui/app/connection.rs:~173 / `connect_failed` — a bad Redis index now calls `open_link` (spawns a worker thread) then `close_link` drops it. Previously the config was validated before any thread started. Wasted thread + channel per refused click; the test assertion "a profile that cannot connect gets no thread" was weakened to match. Prefer validating before spawn (e.g. `Backend` constructor/`prepare` step) or at least note it.
- src/ui/app/connection.rs:~314 (`fail_unsupported`) — `let Unsupported(message) = Unsupported(format!(..));` wraps and immediately unwraps; dead ceremony. Use `let message = format!(..)`. Then `Unsupported` is only produced by `Backend::connect`, where its doc ("is not available on <engine>") does not match its content (a config error text). Fix the doc or rename.
- src/ui/link.rs `Backend::connect(&self, cfg: &ConnConfig)` — the Sql arm does `cfg.clone()`, while `open_connection` owns `cfg` and never uses it afterwards. Take `ConnConfig` by value; drops a clone of a struct with strings.
- src/ui/app/tests/redis.rs:~489 — `drop(workers.last());` drops an `Option<&_>`; no-op. Remove it.
- src/ui/link.rs `Backend::execute` — returns `bool` ("false when the thread has stopped"); `Result<(), Stopped>` or at least a consistent shape with `connect` would read better. Taste only.




