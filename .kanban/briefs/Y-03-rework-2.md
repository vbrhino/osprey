# Y-03 — Password prompt: Enter connects, Connect and Cancel buttons

You implement card Y-03 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-03-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner bug (WSL): the password prompt (`src/ui/password_prompt.rs`, shown by `open_connection` when the
credential store cannot give a password) does nothing on Enter. Enter must connect with the typed password,
and the prompt needs visible buttons.

## Constraints
- Find why Enter is lost before changing anything: candidates are `field.request_focus()` every frame
  next to `lost_focus()`, or an app-wide key handler (tree Enter, editor/run shortcuts in
  `src/ui/app.rs`, `src/ui/app/panels.rs`, `src/ui/tree.rs`) consuming Enter while a modal is open.
  Fix the cause; a key handler must not act while any modal is open.
- Buttons `Connect` (default, also Enter) and `Cancel` (also Esc). An empty password is allowed (Connect
  sends it).
- A connect that then fails shows the error as any failed connect does today; a wrong password must not
  stay cached in `session_passwords` (drop it on an auth failure so the next click asks again).

## Boundaries
`src/ui/password_prompt.rs`, the key handling that swallowed Enter, `answer_password` in
`src/ui/app/connection.rs`, tests.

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
- [ ] kittest: typing a password in the prompt and pressing Enter yields a connect with that password (through the App, not only the prompt type)
- [ ] kittest: clicking Connect does the same; Cancel and Esc close the prompt without connecting
- [ ] kittest: Enter while the prompt is open does not also trigger the tree or editor action it would trigger without the modal
- [ ] test: after an authentication failure the session password of that profile is gone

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
# Y-03 review r1 — test-coverage

Method: mutation runs on a scratch copy (project files untouched).

| Mutation | Caught? |
|---|---|
| `hold_keys_for_modal` disabled | yes (`keys_in_the_password_prompt_do_not_run_the_editor_behind_it`) |
| `ConnectFailed` no longer drops the session password | yes (`a_login_failure_after_the_prompt_…`) |
| Esc no longer closes the prompt | yes |
| `request_focus()` every frame restored (the root cause of the lost Enter) | **no** — all connection tests pass |

## Findings

- src/ui/app/tests/connection.rs:1014 (`enter_in_the_password_prompt_connects_with_the_typed_password`) — passes with the original bug restored (unconditional `field.request_focus()` in `password_prompt.rs`). The comment claims it guards the WSL lost-Enter regression, but kittest's synthetic Enter still yields lost_focus, so it catches nothing about the root cause. Acceptance criterion 1 is met; the regression guard is not. Fix: make the test fail on the old code (e.g. press Enter in the same frame as a focus request, or step frames so focus is re-requested between key and lost-focus read), or drop the WSL claim from the comment.
- src/ui/app/tests/connection.rs:1090 (`keys_in_the_password_prompt_do_not_run_the_editor_behind_it`) — criterion 3 says Enter must not trigger the tree *or* editor action. Only Ctrl+Enter vs. the editor is tested; plain Enter with a tree row selected/focused (tree action) is not. A bug that holds only some keys, or an Enter-triggered tree connect, goes unnoticed. Add a variant with a focused tree row and plain Enter, asserting no extra `Command::Connect`.
- src/ui/app/tests/connection.rs:1060 (`cancel_and_esc_…`) — two scenarios in one test; the first assert failure hides the second. Also the Cancel case never asserts `session_passwords` is empty (only the Esc case does). Split, assert in both.
- src/ui/app/panels.rs:25-43 (`hold_keys_for_modal`/`release_keys`) — no test that with no modal open the keys pass through untouched, and that they are returned to the prompt (only indirectly via Enter test). A bug that always swallows keys, or fails to release them with a modal on top of a non-prompt dialog, is only caught if existing shortcut tests happen to cover it. Add a small pure-ish test on the pair.
- src/ui/app/tests/connection.rs:1128 (`a_login_failure_…`) — fine for criterion 4 but only exercises `ConnectFailed` via the Enter path; a failure reported on the Connect-button path shares code, so no gap. No action.




