# P-09 — Run gate: override and confirm-before-write decisions

You implement card P-09 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-09-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/run_gate.rs` as in `.kanban/architecture.md` (Read-only connections).

## Constraints
- `decide` is pure and tested as a table; `ConfirmDialog::show` is drawing code (an `egui::Modal` or
  `Window` anchored center).

## Boundaries
Only `src/ui/run_gate.rs`.

## Acceptance criteria
- [ ] read-only, override off → `Run { allow_write: false }` (the worker refuses writes itself)
- [ ] read-only, override on → `Confirm { Override, reason }`; reason = the gate's text, or `no write detected` when `check_read_only` passes
- [ ] not read-only, confirm on, `check_read_only` refuses → `Confirm { Write, reason }`; passes → `Run { allow_write: false }`
- [ ] not read-only, confirm off → `Run { allow_write: false }`
- [ ] the dialog shows the kind as title (`Run with writes allowed?` / `This script writes`), the database, the reason and the first 10 lines of the SQL; `Confirm` → `Some(true)`, `Cancel` or Esc → `Some(false)`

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
# P-09 review — test-coverage, round 1

Scope: `git diff build...HEAD` (e506c1a, `src/ui/run_gate.rs`). `cargo fmt --check`, `clippy -D warnings`, `cargo test` (11 run_gate tests) green.

`decide` (AC 1–4): every branch has a test that fails on a plausible break: wrong branch order, `allow_write: true`, override reason, `no write detected`, Write kind on refusal, run on pass, setting off. No findings.

## Findings

- `src/ui/run_gate.rs:159` — Cancel button → `Some(false)` is untested. AC 5 names it explicitly. A bug that wires Cancel to `Some(true)`, or drops it, passes every test (`confirm_button_answers_yes` clicks only Confirm; Esc goes through `should_close`, not the button). This is the dialog's "no", the only thing that stops a write. Add a click-Cancel test that mirrors `confirm_button_answers_yes`.
- `src/ui/run_gate.rs:84-88` / `:314` — the Override title `Run with writes allowed?` is never asserted. The only title test uses `ConfirmKind::Write`. If `title` returned `WRITE_TITLE` for both kinds, or swapped them, half of that would pass. AC 5 requires both titles. Add an assertion for the Override dialog's heading. A direct `title(ConfirmKind::Override)` check is enough, since `draw` is exempt.
- `src/ui/run_gate.rs:95-98` / `:314` — the `…` is tested only on a script longer than 10 lines. An unconditional `push('…')`, or an off-by-one that cuts a script of exactly 10 lines, passes. Add a `shown_lines` case with exactly `SHOWN_LINES` lines: all lines are kept and there is no `…`. This is a pure helper, so it is not exempt.



