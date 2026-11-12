# A-10 — Elasticsearch: credentials never live in the host URL

You implement card A-10 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-10-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

Verified: a host typed as `https://user:pass@host` works (ureq sends Basic auth) and the password sits in `profiles.host`, the history key and the status bar (`src/es/protocol.rs:39-40`).

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. To simulate a
dropped or half-open connection, put a small local TCP proxy (a thread with two sockets) in front of 14330 or
16379 inside the test and kill it. Reference probes of the reviewer (read them, do not copy blindly):
`/private/tmp/claude-501/-Users-rhino-Work/4065dc88-11c0-4c3b-ac46-d61924799dde/scratchpad/probe/src/`.
- Live and UAT: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`src/ui/profiles.rs`, `src/ui/app/connection.rs`, `src/es/protocol.rs`, tests.

## Acceptance criteria
- [ ] test with `http://u:p@h:9200`: saved host `http://h:9200`, user `u`, password in keychain
- [ ] test: the DbKey server_name has no `@`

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
# A-10 review: test-coverage (r1)

Ran `cargo test -q`: no failures. Both ACs have a test that fails if the behaviour breaks.

- AC1 (`http://u:p@h:9200` → host `http://h:9200`, user `u`, password): `src/ui/profiles.rs:929` asserts host, user and the password in `FormAction::Save`. The password goes to the keychain through the `Save` action, as before.
- AC2 (server_name has no `@`): `src/es/protocol.rs:192` asserts `EsConfig::from_conn(..).base_url`. `src/es/worker.rs:144` sets `server_name` from `base_url`, so this covers it indirectly. No test builds the `DbKey` itself.

Findings (none block the ACs):

- src/ui/profiles.rs:929 — `split_userinfo` has one test, covering `user:pass` with no path, no uppercase scheme and a typed user field that was empty. A regression in any of these would not fail:
  - `user@host` with no password: `secret` is `None` and the password typed in the form must survive. Dropping the `if let Some(secret)` guard would wipe it.
  - Userinfo password versus a password already typed in the form: which one wins is untested.
  - A `@` in the password (`rsplit_once`): `u:p@ss@h` must give password `p@ss`. Switching to `split_once` would leak part of the password into the host.
  - A path after the host (`http://u:p@h:9200/es/`): the path must be kept.
  - `HTTP://` and `https://`: the scheme match is case-insensitive.
  - Surrounding whitespace in the host.
  - Add a small table-driven unit test on `split_userinfo` for these.
- src/ui/profiles.rs:225 — `kind == Kind::Elastic` is untested. A SQL Server host that contains `@`, or any non-Elastic profile, must pass through unchanged. Removing the kind guard would not fail any test. Add one case with a non-Elastic kind and a host with `@`.
- src/es/protocol.rs:192 — `without_userinfo` is tested only with `user:pass@` plus a path. Missing: `@` in the password (`rsplit_once`), `user@` with no password, and an `@` in the path or query (for example `http://h:9200/a@b`), where it must not be stripped because the `rest.find('/')` boundary protects it. A path `@` bug would not fail anything. Add 2–3 asserts to the existing test or a sibling.
- src/es/protocol.rs:192 — `base_url` is the only thing asserted. AC2 names the DbKey. If someone changes `worker.rs:144` to use another field, no test fails. Optional: assert the `DbKey.server_name` in a worker test with a userinfo host (`src/es/worker.rs` tests around lines 627 and 753 build configs).




