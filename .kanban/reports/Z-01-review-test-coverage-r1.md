# Z-01 review — test-coverage, round 1

Ran `cargo test -q`: green. Diff reviewed: `git diff build...HEAD`.

Findings:

1. tests/live.rs:4880 — the "never retried without a click" criterion has no non-ignored test. The live test proves one TCP connection for one `Command::Connect`. It does not cover the app-side paths the criterion names: health widget and test-connection button. `poll_health` skips links with `server.is_none()`, so a failed login is not re-asked today. Nothing fails if that guard goes, or if a failed test-connection with `Auth::Windows` is re-sent on its own. Add a stub-backend test (like `src/ui/app/tests/test_connection.rs`) with a Windows profile whose connect/test fails. After several frames and a `poll_health` past 60 s, assert exactly one connect/test request reached the stub. This matters because repeated NTLM failures lock a domain account.

2. src/conn/config.rs:151 — the Password half of "with `Password` it equals `AuthMethod::sql_server(user, pw)`" is checked only by the prefix `SqlServer(SqlServerAuth { user: "app"`. It is also checked with `Auth::Password` only; `Auth::None` falling to `sql_server` is untested. Weak, but the same limit holds for the Windows test, because the password is redacted in `Debug` (stated in the comment). Optional: assert the full `format!("{:?}", AuthMethod::sql_server("app","pw"))` string. Also add a case for `Auth::None` → SQL login.

3. src/ui/profiles.rs (`a_sql_server_form_offers_windows_and_saves_it`) — the test only picks Windows after the form already shows the SQL choice. It does not assert the `DOMAIN\user` hint is absent under SQL Server login. A hint shown unconditionally would pass. The hint is also asserted by `texts(&shapes).contains("DOMAIN\\user")`, which matches any drawn text, not the user field. The user is typed via `type_in(.., r"DOMAIN\user", ..)`, so the hint must exist in the user field at that point; that part is sound. Add the negative assertion before the pick.

4. src/store/transfer.rs:617 — the export/import test saves with `file_of(&source, None)` and imports with `Choice::KeepBoth` into an empty store. That covers the JSON round trip of `auth`, so it is adequate. Missing: the import conflict path `same_name` compares `old.cfg.auth == new.cfg.auth`. A saved SQL-login profile with the same name as an imported Windows profile must be seen as a difference, not as identical. No test covers a Windows-vs-Password difference there. A regression that dropped `auth` from the comparison would silently skip the import.

5. src/store/profiles.rs:620 — "existing rows still read `password`" is covered by the legacy-row test in db.rs:~604 (adjusted to `cfg.auth`). Good. No finding.

6. Live test (tests/live.rs:4879) asserts `Login failed` text and one connection, within `QUERY_WITHIN`. It is `#[ignore]`, which the card asks for. It could not be run here; not verified against the container.

VERDICT: rework

KANBAN-DONE Z-01
