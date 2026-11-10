# P-10 — App: override toggle, confirm before write, cancel

You implement card P-10 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-10-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire `run_gate`, the settings and cancel into `src/ui/app.rs` as in `.kanban/architecture.md`.

## Constraints
- App state gains `override_on: bool`, `confirm: Option<ConfirmDialog>`; nothing else new beyond what the
  criteria need.

## Boundaries
Only `src/ui/app.rs`.

## Acceptance criteria
- [ ] the editor bar of a read-only connection shows the toggle; it resets after the next run is sent or cancelled in the dialog
- [ ] a run goes through `decide`; `Confirm` opens `ConfirmDialog`; confirm sends `Execute` with the decided `allow_write` (true for `Override`), cancel sends nothing; history records only sent runs
- [ ] on `ContextChanged` to a key with no stored setting while the connected profile is `Acceptance` or `Production`: `set_confirm_writes(key, true)`; otherwise nothing is stored (unset = off)
- [ ] the connection bar shows `Confirm writes: on/off` for the current database and toggles it
- [ ] while a query runs: a `Cancel` button and Esc set `worker.cancel`; the status shows `cancelling…` until the worker answers
- [ ] tests on test channels: override flow sends `allow_write: true` once; confirm-writes flow sends nothing on cancel; the acc/prod default is stored only when unset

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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# P-10 review — test-coverage, round 2

Scope: the fix commit aef9eb5 against the round 1 findings. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (318 passed).

## Round 1 findings

- Acceptance default (:273): fixed. The test loops over Acceptance and Production.
- Unreadable setting, fail-safe (:302): fixed by `an_unreadable_setting_still_confirms_a_sensitive_database`. Default not saved: fixed by `a_default_the_store_refuses_leaves_the_database_unconfirmed_and_says_so`, using a `CHECK` table that reads empty and refuses every insert.
- Refused toggle: fixed by `a_refused_confirm_writes_toggle_leaves_the_bar_where_the_store_is`, which fails if the bar flips before the store answers.
- `confirm.is_some()` guard: fixed. A second `run` while the question is open must leave the dialog's `sql()` unchanged.
- Cancel and Esc while idle: fixed. Before the run and after it ends: no `CANCEL` drawn, and Esc does not set the flag.
- Label without a database: fixed.

## New finding in the fix

- `src/ui/app.rs:272` — `retire_run_state` drops the open question (`self.confirm = None`) on `Disconnected` and `Connected`, but no test covers that half. `a_database_switch_or_a_new_connection_retires_the_question_and_the_override` (:3092) has a question open only for the `ContextChanged` step. By the `Disconnected` and `Connected` steps the question is already gone, and those steps assert only `override_on`. If `self.confirm = None` is removed from `retire_run_state`, every test still passes. Why it matters: a connection that drops while the dialog is open keeps the question. Confirming it then sends the script with `allow_write: true` after the user reconnects, possibly to a different server. Fix: open the question again (`app.override_on = true; app.run(..)`) before the `Disconnected` and `Connected` steps, and assert `app.confirm.is_none()` and that nothing was sent.



