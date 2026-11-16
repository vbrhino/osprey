# Review brief Z-01 — facet: test-coverage

You review ONE facet of card Z-01. You do not fix anything; you do not commit.

## The card
## Story

As a user whose SQL Server access is granted to my domain account (IntelliJ: "Windows credentials"), I want a SQL Server profile to log in as `DOMAIN\user` with my domain password, so that I reach those servers from Osprey on Linux/WSL, where single sign-on is not available.

## Scope

- `Auth::Windows` (stored label `windows`) for SQL Server profiles only
- tiberius features `sspi-rs` (Unix NTLM) and `winauth` (Windows) on; `ConnConfig.auth` picks `AuthMethod::windows` or `AuthMethod::sql_server`
- profile form: SQL Server shows an Authentication choice `SQL Server login` / `Windows (NTLM)`; with Windows the User hint is `DOMAIN\user`
- password in the credential store as for any profile; export/import carries `windows`

## Out of scope

- Kerberos (`AuthMethod::Integrated`, kinit, keytabs) and single sign-on without a password
- a Windows build
- Windows authentication for Redis or Elasticsearch

## Acceptance criteria

- [ ] store test: a SQL Server profile saved with `Auth::Windows` reopens with `Auth::Windows`; existing rows still read `password`
- [ ] test: `ConnConfig` with `auth = Windows`, user `ACME\\ada` builds a tiberius config whose auth equals `AuthMethod::windows("ACME\\ada", pw)`; with `Password` it equals `AuthMethod::sql_server(user, pw)`
- [ ] kittest: the SQL Server form offers `SQL Server login` / `Windows (NTLM)`; picking Windows shows the `DOMAIN\user` hint and saves `Auth::Windows`; Redis and Elasticsearch forms do not offer it
- [ ] test: export then import of a Windows profile keeps `Auth::Windows`
- [ ] live (`tests/live.rs`, ignored, local SQL Server 127.0.0.1:14330): a Windows profile `OSPREY\nobody` sends an NTLM login and gets `ConnectFailed` carrying the server's login error (the container has no domain), within the connect timeout, with exactly one login attempt
- [ ] a failed Windows login is never retried by the app on its own (no reconnect loop, no second attempt from the health widget or the test-connection button without a click)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
