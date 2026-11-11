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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# S-10 review — architecture, round 1

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Scope: card names connection.rs + password_prompt.rs; extra touches are app.rs (2 fields + 1 call) and ui/mod.rs (`pub mod`). Both unavoidable wiring, not a finding. No Cargo.toml/lib.rs change. No new traits/generics.

Findings:
- src/ui/password_prompt.rs:46 — `egui::Id::unique(MODAL)` mints a new id every frame; the const doc says "so its state survives across frames", which it cannot. Modal/area state resets each frame and a fresh entry piles up in egui memory per frame while the prompt is open. Use `egui::Id::new(MODAL)`.
- src/ui/app/connection.rs:167-176 — a typed password is cached in `session_passwords` and wins over the keychain with no way out. A wrong password is reused on every reconnect, never re-prompted (the keychain is never consulted, so no failure triggers the prompt). Editing the profile and saving a new password does not update/clear the entry (`set_password` fails → "not stored", map untouched). The user is stuck until restart. Clear the entry on connect failure of a typed password and/or on profile save/edit (same place as the removal at connection.rs:414).
- src/ui/app/connection.rs:172 — `profile_error` is still set when the prompt opens, and is not cleared on Esc/Connect; a stale keychain error stays in the status line after cancel. Clear it in `answer_password`, or drop it if the prompt replaces it (test still asserts it at tests/connection.rs ~219).
- src/ui/app/connection.rs:511 — prompt stays open if its profile is deleted meanwhile; `answer_password` then reinserts a password for a gone id (leak of the secret in memory until exit). Close the prompt in the delete path when `prompt.profile.id == Some(id)`.
- src/ui/password_prompt.rs:11 — `PartialEq` on `PromptAction` unused; drop it.



