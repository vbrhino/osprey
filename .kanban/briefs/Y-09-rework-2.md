# Y-09 — Crash log and the Ctrl+A crash

You implement card Y-09 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-09-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner bug (WSL, Belgian AZERTY): pressing Ctrl+A closes the app. The app has no quit shortcut, so this is
probably a panic, and a panic of a GUI started from a shortcut leaves no trace.

## Constraints
- Install a panic hook in `main` (keep the default hook's behaviour too): append time, version, the panic
  message, location and a backtrace (`std::backtrace::Backtrace::force_capture`) to `crash.log` in the
  app data dir (the dir `src/store/db.rs` uses). Never write cell values or passwords: only the panic
  payload and backtrace.
- Then find the Ctrl+A crash: drive the App with kittest and send Ctrl+A (`Modifiers::COMMAND`, key A,
  and also as an `Event::Text`/`Key` pair as winit sends it) in each focus state: no focus, the SQL
  editor, the filter bar, the grid with a selected cell, the index tree, the key tree, a password prompt,
  the profile form. Any panic found is fixed at its cause and keeps its test.
- If no panic reproduces, say so in the report; do not guess a fix.

## Boundaries
`src/main.rs` (hook), the code that panics, tests. No keyboard-layout remapping.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Acceptance criteria
- [ ] test: a panic on a thread appends message, location and backtrace to crash.log in the data dir (temp dir in the test)
- [ ] kittest: Ctrl+A in each focus state listed in the brief leaves the app running
- [ ] report names the panic found and its cause, or states that none reproduced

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
# Y-09 review r1 — test-coverage

- src/ui/app/tests/ctrl_a.rs:47 `still_drawing` — asserts only that the "File" label exists. A Ctrl+A that sends `ViewportCommand::Close` (the reported symptom: "app closes") or sets a quit flag leaves the menu drawn in kittest, so 6 of 8 tests would still pass. Only a panic is caught, and none reproduced. Also assert the sent viewport commands/close request after the keys (e.g. `harness.ctx.input(|i| i.viewport().close_requested())` / no `ViewportCommand::Close` in the output), or the app's own quit state.
- src/ui/app/tests/ctrl_a.rs:171,180 profile form / password prompt — assert `is_some()` (form still open) but not `still_drawing`; asymmetric. Ctrl+A in a field of the form that closes only the window would pass. Same fix as above.
- src/main.rs:~150 backtrace assertion `text.contains("stack backtrace") || text.contains("0:")` — "stack backtrace" is never in `Backtrace` Display; `"0:"` matches any timestamp with a 0 before a colon (e.g. `10:05`) or a frame `0:`. Does not prove a backtrace is written (AC: "message, location and backtrace"). Assert on a frame of the test itself, e.g. `a_panic_on_a_thread_is_appended_to_the_crash_log` or `std::thread`, or a `   0:` line start.
- src/main.rs hook test — installs a process-global hook in a test binary that runs tests in parallel; a concurrent panicking test would append to this log or the `take_hook()` reset swallows another hook. Low risk now, but no isolation (no serial guard). Also the "default hook still runs" and "unwritable log dir → no double panic, stderr only" branches are untested (hook panicking inside a panic aborts the process).
- src/main.rs `crash_log_path` — untested: AC says "in the data dir"; nothing checks that the path is the store's data dir (`ProjectDirs("", "", "osprey")` duplicated from the store). Divergence from the store's dir would go unnoticed. Test it against the store's dir function, or reuse that function.
- Ctrl+A focus states: AC says "each focus state listed in the brief"; the brief lists none, so coverage can't be checked against it. Untested plausible states: Ctrl+A with a modal/dialog open (confirm, settings, AI panel), with the results grid header focused, in the tab rename box, and in the connection tree search box.
- Report AC met (names none reproduced) — fine.




