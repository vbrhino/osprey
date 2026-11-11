# S-10 — No keychain: ask the password per session

You implement card S-10 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/S-10-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Make the app usable where no OS keychain exists, without weakening how secrets are stored (architecture:
section `Point-and-click search, server health, install` of `.kanban/architecture.md`, "Install and platforms").

## Constraints
- `src/ui/app.rs` is the struct, constructors, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/*.rs` by concern, tests in `src/ui/app/tests/*.rs`. Keep `app.rs` from growing.
- Today `open_connection` (`src/ui/app/connection.rs` ~158) stops with the keychain error.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/` (the default); never set `CARGO_TARGET_DIR` to a shared dir.

## Boundaries
`src/ui/app/**`, `src/ui/password_prompt.rs`, `src/ui/mod.rs` (one line).

## Acceptance criteria
- [ ] when reading the keychain fails, connect opens a modal `Password for <profile>` (masked, Enter = connect, Esc = cancel) with the note `Not stored: no keychain on this system`; the password is kept in memory for this run only and used for reconnects (tested with a failing fake keychain)
- [ ] saving a profile with a password while the keychain fails says `Password not stored: no keychain on this system` and saves the rest (tested)
- [ ] with a working keychain nothing changes (existing tests pass)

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

### architecture
# S-10 review — architecture, round 2

Checks: fmt, clippy -D warnings, tests all pass.

Round-1 findings:
- Stale/wrong typed password: fixed (cleared in `connect_failed`, on profile save with password, on delete).
- Stale `profile_error`: fixed (cleared in `answer_password`).
- Prompt open on profile delete: fixed.
- Unused `PartialEq`: fixed.
- **NOT fixed** — src/ui/password_prompt.rs:38 — `egui::Id::unique(MODAL)` still mints a new id every frame; the const doc ("so its state survives across frames") is false, and egui memory gains an entry per frame while the prompt is open. Replace with `egui::Id::new(MODAL)`.

No new defects from the fixes.



