# Q-13 — review test-coverage r1

Scope: `git diff build...HEAD` (`0e734de`).

## Checked

- `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: green, 751 passed / 5 ignored (lib), 43 ignored live, 2 integration.
- `cargo test -- --list`: 801 entries; the diff adds or removes no `#[test]` and no test fn. 13 assert lines removed, 13 added: only the `app.<field>` → `app.link.<field>` path and rustfmt rewrapping changed, so no assertion was dropped or weakened.
- AC1 (fields moved): structural; the compiler enforces it, and no test is needed.
- AC2 (move, same tests): holds, see above.
- AC3 (worker only through `events()`, `cancel_flag()`, `link.backend`): the only reads of `WorkerHandle` outside the tests are `link.rs:54`, `link.rs:61`, `run.rs:324`, `app.rs:978`. Each path has a test that would fail if it broke:
  - `events()`: every test that feeds events through `app_on_channels` (`tests/mod.rs:123`) goes through `drain_events` → `link.events()`.
  - `cancel_flag()`: the cancel tests in `tests/gate.rs` read the flag that `request_cancel` sets.
  - `link.backend` send: every command-asserting test reads the `Receiver<Command>`.
  - `on_exit` Shutdown: the test in `tests/run.rs`.
- `Link` has no tests of its own. That is correct: its two accessors are one-line matches that the app tests above already exercise, and a direct test would only restate the implementation.

## Findings

None.

VERDICT: accept

KANBAN-DONE Q-13
