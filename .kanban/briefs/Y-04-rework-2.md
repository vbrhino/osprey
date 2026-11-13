# Y-04 — Test connection button in the profile form

You implement card Y-04 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-04-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner requirement: a `Test connection` button in the profile form (`src/ui/profiles.rs`), so connection
details can be checked before the profile is saved.

## Constraints
- The button uses the form's current values and the typed password; when the password field is empty and
  the profile is saved, the stored password (credential store via the `Keychain` seam), and with
  `Auth::None` none.
- The test runs off the UI thread (one short-lived connection, the profile's connect timeout, then
  closed). It never writes anything and never runs user SQL. Per engine: SQL Server `SELECT
  @@VERSION` (first line), Redis `PING` + `INFO server` (redis_version), Elasticsearch `GET /` (version
  number, cluster name). Reuse existing connect code per engine (`src/db`, `src/kv`, `src/es`); do not
  duplicate TLS or auth handling.
- Result under the buttons: a spinner while running; then "Connected: <server version>, <ms> ms" in the
  positive colour, or the error text (the same text a failed connect shows) in the error colour. Editing a
  field clears a shown result. A test still running when the form closes is dropped, its result ignored.
- The read-only gate is irrelevant (nothing is run that writes), but the test must also work for
  read-only profiles.

## Boundaries
The profile form, a small test-connection function per engine (or one dispatching on `Kind`), tests. No
change to how saved profiles connect.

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
- [ ] live SQL: Test connection with the test server's details shows 'Connected:' and the SQL Server version, nothing saved to the store
- [ ] live SQL: a wrong password shows the login error, the form stays open with its values
- [ ] live Redis and live ES: Test connection shows the server version
- [ ] kittest: editing a field after a result clears it; closing the form while a test runs does not crash or show a stale result later
- [ ] test: with an empty password field on a saved profile the stored password is used; with Auth::None no credential store call is made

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
# Y-04 review — test-coverage (r1)

Ran: fmt, clippy -D warnings clean; `cargo test --lib` 1515 pass (4 new kittests present). Live tests not run (need servers).

## Findings

1. src/ui/app/connection.rs `start_test` (new) — typed-password-wins branch `(Some(typed), _)` untested. The only password test uses an empty field. Bug "stored password always used, typed ignored" (the point of testing a changed password) passes all tests. Add: saved profile + stored pw + typed pw → stub sees AUTH with typed.
2. src/ui/app/connection.rs `stored_password` Err paths (`Lookup::Ask`, `Lookup::Locked` → `fail_test`) untested. Nothing proves a locked/unavailable store shows `NO_STORED_PASSWORD`/`LOCKED_VAULT` instead of testing with an empty password or hanging. `BROKEN` is already available as a seed.
3. src/ui/app/connection.rs `(None, None) => Ok(String::new())` untested: a new (unsaved) profile with empty password must not touch the store. A new-profile kittest would pin it.
4. src/ui/profiles.rs `prepared(false)` / `validate(.., named)` — pure helpers, no unit test. "A test needs no name" (nameless form still tests) and "Save still demands a name" are not asserted; swapping `named` flags or dropping the check breaks Save/Test with no failing test. Same for the refactor of Save into `prepared(true)`: Auth::None clearing user/password, API-key user clear, and ES userinfo split (`split_userinfo` host/user/secret reaching the test request) have no test through the new path. Test-time validation errors (`Test::Shown(Err)` on bad host/port) also unasserted.
5. src/ui/app/tests/test_connection.rs — AC "nothing saved to the store" has no test. Nothing asserts the profile list / credential store is unchanged after a test click (e.g. no new profile, no password written, form still open). A test that saved would pass.
6. AC "wrong password shows the login error, the form stays open with its values" — only covered by the ignored live SQL test, which calls `test_connection` directly and does not exercise the form. No kittest for a failing test (stub that errors, e.g. `-ERR`/WRONGPASS or closed port): error line shown, `profile_form.is_some()`, fields intact. The error rendering branch (`Test::Shown(Err)`) and the `Err` poll path are untested.
7. src/ui/app/tests/test_connection.rs:`editing_a_field_clears_the_shown_result` — only toggles one checkbox. `fields()` compares profile/password/database/api_key; a regression dropping `password`, `database` or `api_key` from the tuple still passes. Cheap to add a typed-text case (password or host).
8. src/ui/app/tests/test_connection.rs:`closing_the_form_while_a_test_runs_drops_its_result` — weak on "stale": the new form is a fresh `ProfileForm` whose `test` is `Idle`, so it passes even if the answer were retained anywhere harmless. Also the last `query_by_label_contains("error")` is label-fragile. It does catch a panic/hang on send. Acceptable; strengthen by asserting a *second* test on the reopened form shows its own result, not the old one.
9. `Test connection` disabled while `Running` (`add_enabled(!running…)`) untested: double-click spawning two threads/two connections not caught. Assert the stub saw exactly one connection/PING after clicking twice.
10. src/es/worker.rs `version_text` / `test_connect` formatting (OpenSearch vs Elasticsearch, missing `number`, empty/missing `cluster_name` → no suffix) and src/conn/probe.rs `Connected: {server}, {n} ms` — pure formatting with no offline test; only ignored live tests (ES live test also silently returns when no server). Unit test `version_text` on JSON bodies (pure, no network). `version_text` was extracted from `server_version`, so existing ES tests may cover the Elasticsearch case indirectly, but not OpenSearch/cluster suffix.
11. tests/live_redis.rs `test_connection_shows_the_version` — does not run `test_connect`'s PING failure path; fine. Redis wrong-password not required by AC. No finding beyond noting live Redis/ES assert only prefix (`starts_with("Connected: Redis ")` accepts any version) — acceptable per AC "shows the server version".

## Severity
Defects in this facet: 1, 2, 5, 6 (AC-bearing behaviour with no failing test); 4, 7, 9 are real gaps in changed logic. 3, 8, 10 minor.




