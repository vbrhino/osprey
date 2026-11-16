# Z-01 — Windows authentication (NTLM) for SQL Server profiles

You implement card Z-01 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Windows
authentication" is yours; its signatures are binding) and the card `.kanban/*/Z-01-*.md`. Nothing else on the
board concerns you.

## Goal
The owner works on a Windows laptop in WSL; their SQL Servers grant access to the domain account (IntelliJ
logs in with "Windows credentials"). From Linux there is no single sign-on, so Osprey logs in with NTLM:
`DOMAIN\user` + the domain password. vendor/tiberius (0.13) already implements this behind feature
`sspi-rs` (`AuthMethod::windows`, NTLM via the `sspi` crate, `src/client/connection.rs`).

## Constraints
- `Cargo.toml`: add `"sspi-rs"` and `"winauth"` to the tiberius features (keep the rest).
- `vendor/tiberius/Cargo.toml`: `[target."cfg(unix)".dependencies.sspi]` `version = "0.18"` → `"0.23"`. sspi
  0.18–0.20.0 pin `crypto-common =0.2.0-rc.*`, which clashes with `chacha20poly1305 =0.11.0` (the vault);
  0.23 resolves and compiles against the vendored code unchanged (checked by the overseer). That one line is
  the only vendor edit; add it to the patch list in `scripts/tiberius-patch.sh` if the script keeps one.
- `Auth::Windows` in `src/store/profiles.rs`, label `windows`; `Auth::parse` reads it. No migration (the `auth`
  column is TEXT).
- `ConnConfig` gets `pub auth: Auth` (or a `windows: bool`, see architecture.md: use what it says).
  `to_tiberius` uses `AuthMethod::windows(&user, &password)` for Windows, `sql_server` otherwise. The user is
  passed as typed (`DOMAIN\user`); tiberius splits the domain.
- Profile form (`src/ui/profiles.rs`): for SQL Server an Authentication combo `SQL Server login` /
  `Windows (NTLM)`, mirroring how Redis/ES show theirs. Windows keeps User and Password visible; the User
  field hint reads `DOMAIN\user`. `Auth::Windows` is only reachable for `Kind::Mssql`; switching kind away
  resets it to `Password`.
- Every place that treats `Auth::Password` as "has a password" (keychain read, password prompt, transfer,
  `PasswordChange`) treats `Windows` the same: grep `Auth::` and decide per site.
- A domain account locks after a few bad passwords: a failed Windows login must never be retried without a
  user click. Check the DB worker's reconnect paths (`src/db/worker.rs`) and the health widget; if any of them
  re-logs-in after a *login* failure, stop that for every auth (and say so in the report).
- The password is never logged or put in an error; the `Debug` of `ConnConfig` keeps printing `***`.

## Boundaries
`Cargo.toml`, `Cargo.lock`, `vendor/tiberius/Cargo.toml`, `scripts/tiberius-patch.sh`, `src/store/profiles.rs`, `src/store/transfer.rs`, `src/conn/config.rs`, `src/ui/profiles.rs`,
`src/ui/app/connection.rs`, `src/ui/app/passwords.rs`, `src/db/worker.rs` (only if the retry rule needs it),
`tests/live.rs`, and their tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, then the live suite with the
prefix in the working rules (`--test live -- --ignored --test-threads=1`). The release-only sort perf test may
fail in debug; say so, do not touch it.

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


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# Z-01 review — test-coverage, round 1

Ran `cargo test -q`: green. Diff reviewed: `git diff build...HEAD`.

Findings:

1. tests/live.rs:4880 — the "never retried without a click" criterion has no non-ignored test. The live test proves one TCP connection for one `Command::Connect`. It does not cover the app-side paths the criterion names: health widget and test-connection button. `poll_health` skips links with `server.is_none()`, so a failed login is not re-asked today. Nothing fails if that guard goes, or if a failed test-connection with `Auth::Windows` is re-sent on its own. Add a stub-backend test (like `src/ui/app/tests/test_connection.rs`) with a Windows profile whose connect/test fails. After several frames and a `poll_health` past 60 s, assert exactly one connect/test request reached the stub. This matters because repeated NTLM failures lock a domain account.

2. src/conn/config.rs:151 — the Password half of "with `Password` it equals `AuthMethod::sql_server(user, pw)`" is checked only by the prefix `SqlServer(SqlServerAuth { user: "app"`. It is also checked with `Auth::Password` only; `Auth::None` falling to `sql_server` is untested. Weak, but the same limit holds for the Windows test, because the password is redacted in `Debug` (stated in the comment). Optional: assert the full `format!("{:?}", AuthMethod::sql_server("app","pw"))` string. Also add a case for `Auth::None` → SQL login.

3. src/ui/profiles.rs (`a_sql_server_form_offers_windows_and_saves_it`) — the test only picks Windows after the form already shows the SQL choice. It does not assert the `DOMAIN\user` hint is absent under SQL Server login. A hint shown unconditionally would pass. The hint is also asserted by `texts(&shapes).contains("DOMAIN\\user")`, which matches any drawn text, not the user field. The user is typed via `type_in(.., r"DOMAIN\user", ..)`, so the hint must exist in the user field at that point; that part is sound. Add the negative assertion before the pick.

4. src/store/transfer.rs:617 — the export/import test saves with `file_of(&source, None)` and imports with `Choice::KeepBoth` into an empty store. That covers the JSON round trip of `auth`, so it is adequate. Missing: the import conflict path `same_name` compares `old.cfg.auth == new.cfg.auth`. A saved SQL-login profile with the same name as an imported Windows profile must be seen as a difference, not as identical. No test covers a Windows-vs-Password difference there. A regression that dropped `auth` from the comparison would silently skip the import.

5. src/store/profiles.rs:620 — "existing rows still read `password`" is covered by the legacy-row test in db.rs:~604 (adjusted to `cfg.auth`). Good. No finding.

6. Live test (tests/live.rs:4879) asserts `Login failed` text and one connection, within `QUERY_WITHIN`. It is `#[ignore]`, which the card asks for. It could not be run here; not verified against the container.




