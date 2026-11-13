# Y-01 — Profiles without authentication

You implement card Y-01 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-01-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
The owner's Elasticsearch on TST (over VPN) has no authentication. Today every saved profile reads the
keychain on connect (`open_connection` in `src/ui/app/connection.rs`), and a keychain that cannot be read
(WSL: "no default store has been set") opens the password prompt, so a profile without credentials cannot
connect. A profile must be able to say it has no password, and then never touch the credential store.

## Constraints
- `Profile` gets `auth: Auth` (`src/store/profiles.rs`), `enum Auth { None, Password }`, one-line docs.
  Store migration 7: column `auth` (TEXT NOT NULL DEFAULT 'password'); existing rows keep `password`.
- Profile form: an "Authentication" choice above User/Password. Elasticsearch: `None`, `Basic (user +
  password)`, `API key` (API key = empty user + password, as `src/es/protocol.rs` already reads it; keep
  that rule). Redis: `None`, `Password` (user optional, ACL). SQL Server: always `Password`, no choice
  shown. With `None` the user and password fields are hidden and saving clears any stored password for
  the profile (ignore a store that cannot be reached; say nothing).
- `open_connection`: `Auth::None` connects with empty user and password, no keychain read, no prompt.
- An ES or Redis profile pasted as `http://host:9200` without userinfo defaults to `None` in a new form.

## Boundaries
Profiles, the profile form, `open_connection`, the store migration, their tests. No change to the credential
store itself (that is Y-02).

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
- [ ] test: an ES profile with `Auth::None` connects without calling `keychain.password` and without a prompt, also when the keychain fn returns an error
- [ ] test: migration 7 leaves existing profiles on `Auth::Password`
- [ ] kittest: choosing None in the ES form hides User and Password and saves `Auth::None`
- [ ] live ES: a profile with `Auth::None` against a server without security returns `_cat/indices` (use a test that starts from the existing live_es helpers; if the test ES requires auth, assert the 401 is shown as an auth error, not a keychain error)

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
# Y-01 review: test-coverage, round 1

`cargo test -q` passes. The ACs are covered by a test each, but with gaps in the edge cases.

Findings:

- src/ui/profiles.rs:1255 (`choosing_none_hides_user_and_password_and_saves_no_credentials`): the test never types a password, so `assert_eq!(password, None)` holds trivially. Dropping `self.password.clear()` on Save (profiles.rs:265) would still pass. A typed password would then reach the keychain via `FormAction::Save`. Type a password before choosing None; assert `password == None`.
- src/ui/app/tests/es.rs:90: connect is tested for ES only, but the card scope says "ES and Redis". The guard in `open_connection` is kind-independent, but there is no Redis connect test with `Auth::None` and a broken keychain. Add one in tests/redis.rs. It also pins that `cfg.user` is cleared (connection.rs:187), which no test asserts. Seed a user on the profile and assert it is empty in the `Connect` cfg.
- src/ui/app/connection.rs:424: the new save branch for `Auth::None` has no test. A `Auth::None` save should do three things:
  - remove the id from `session_passwords`;
  - call `delete_password` so the stale keychain entry goes (assert `stored_password(id) == None` after seeding one);
  - not error when `store_error` is set or the keychain is broken.
  Removing the branch would leave a stale password behind, and a broken keychain would show `PASSWORD_NOT_STORED` on a profile with no password. Nothing catches either.
- src/ui/app/tests/es.rs:90: the test never asserts that `keychain.password` was not called. It relies on BROKEN producing a prompt or error as a side effect. The `Auth::None` guard sits before the `session_passwords` arm, and that ordering is untested. Add a case with a session password present. The `cfg.auth == None` assertion partly covers it.
- src/ui/profiles.rs:1280 (`a_new_form_with_a_bare_url_starts_on_none`): the comment promises "one with userinfo is not", but only the bare-URL case is tested. Missing:
  - `http://user:pw@host` leaves or sets Password;
  - a host that is not http(s) leaves Password;
  - an existing profile (`id.is_some()`) is not touched;
  - `auth_picked` stops the guess.
  Any regression in `guess_auth_from_host` besides the bare-URL case goes unnoticed. This is real new behaviour with no stated AC, so add cases for it or remove the heuristic.
- src/ui/profiles.rs:187-290: the API-key mode is new, with no test:
  - `api_key` is derived from `id.is_some() && cfg.user.is_empty()`;
  - the label switches to "API key" and the User field is hidden;
  - Save clears the user.
  An edit of a stored basic-auth profile with an empty user flips to API key silently. Add one test per behaviour: the label, the hidden user, and the saved user being empty.
- src/ui/profiles.rs:258: for MSSQL, Save forces `Auth::Password`. No test pins that SQL Server forms show no Authentication row and cannot save None. Add a minimal kittest, because SQL Server auth is out of scope and must not change.
- src/store/profiles.rs:79 (`Auth::parse`): no test that an unknown label falls back to `Password` (documented as the safe default). Auth::None is round-tripped through the existing equality tests, but the fallback is not. A one-line store test is enough.
- tests/live_es.rs:191: the test passes on both outcomes by design, so it cannot fail on a regression in the connected branch. It also builds `EsConfig::from_conn` directly instead of going through a profile with `Auth::None`. It therefore proves the ES client works unauthenticated, not that `Auth::None` yields that config. This is acceptable per the AC wording, but the unit test in es.rs carries the `Auth::None` path alone. Its `ConnectFailed` message check is fine. Note the `.unwrap()` on env vars is not guarded beyond `live_server()`.




