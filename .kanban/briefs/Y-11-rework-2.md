# Y-11 — Password prompt: save the password in the chosen store

You implement card Y-11 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-11-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner (WSL, vault store): a password is asked again for every connection. Profiles migrated without their
passwords; the password prompt (`src/ui/password_prompt.rs`, answered in `answer_password` in
`src/ui/app/connection.rs`) keeps a typed password for this session only (`NOT_IN_VAULT` text in
`src/ui/app/passwords.rs`). The user must be able to save it in the chosen store from the prompt.

## Constraints
- The prompt gets a checkbox `Save in <store name>` (OS keychain / Osprey vault), checked by default;
  not shown when the store is `This session only`.
- Checked: the password is written to the chosen store (`write_password`) only after the connection
  opened successfully (a wrong password is never stored); the session copy stays as today.
- A locked vault at that moment: the existing unlock flow (`Lookup::Locked`, `AfterUnlock`) runs once,
  then the write; never a second master-password prompt in the same session.
- A write error shows in the status line; the connection stays open.
- The note under the prompt drops "edit the profile to save it there" when the checkbox is offered.

## Boundaries
`src/ui/password_prompt.rs`, `answer_password`/connect success handling, `src/ui/app/passwords.rs` write
path, tests. No change to the store choice dialog or the vault format.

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
- [ ] kittest: vault store, profile without stored password: type password with Save checked, connect succeeds (live SQL), close and reopen the connection: no prompt; the vault holds the password
- [ ] kittest: a failed connect with Save checked writes nothing to the store
- [ ] kittest: with Save unchecked the password is kept for the session only (reopen: no prompt; new App with the same vault: prompt)
- [ ] kittest: store 'This session only' shows no checkbox
- [ ] kittest: opening three profiles in a row after one vault unlock never shows the unlock modal again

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
