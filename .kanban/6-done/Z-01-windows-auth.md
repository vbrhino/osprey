---
id: Z-01
title: Windows authentication (NTLM) for SQL Server profiles
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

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

- [x] store test: a SQL Server profile saved with `Auth::Windows` reopens with `Auth::Windows`; existing rows still read `password`
- [x] test: `ConnConfig` with `auth = Windows`, user `ACME\\ada` builds a tiberius config whose auth equals `AuthMethod::windows("ACME\\ada", pw)`; with `Password` it equals `AuthMethod::sql_server(user, pw)`
- [x] kittest: the SQL Server form offers `SQL Server login` / `Windows (NTLM)`; picking Windows shows the `DOMAIN\user` hint and saves `Auth::Windows`; Redis and Elasticsearch forms do not offer it
- [x] test: export then import of a Windows profile keeps `Auth::Windows`
- [x] live (`tests/live.rs`, ignored, local SQL Server 127.0.0.1:14330): a Windows profile `OSPREY\nobody` sends an NTLM login and gets `ConnectFailed` carrying the server's login error (the container has no domain), within the connect timeout, with exactly one login attempt
- [x] a failed Windows login is never retried by the app on its own (no reconnect loop, no second attempt from the health widget or the test-connection button without a click)

## Artifacts

- brief (= plan): `.kanban/briefs/Z-01.md`
- design: `.kanban/architecture.md` (section "Windows authentication")
- reports: `.kanban/reports/Z-01-*.md`

## Log

- 2026-11-10 overseer: nice to have, parked. Not ready: refine to `type: build` and write the brief before it can be pulled. Check the client's policy before using it against their servers.
- 2026-11-16 `1-requirement` — owner 2026-11-16: "de 'windows authentication' (zoals in intelliJ) ... die wil ik dus werkende hebben in Osprey" on the WSL laptop. Refined to a build card: NTLM with DOMAIN\user + password (tiberius 0.13 `sspi-rs`, pure Rust, already in vendor/tiberius); SSO is impossible from WSL. Client policy: the owner uses this account against these servers daily from IntelliJ; their call.
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 15:56 kanban-flow: implement on local
- 2026-11-16 16:17 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-16 16:18 overseer: functional accept — functional accept: Auth::Windows (SQL Server only) → AuthMethod::windows via sspi 0.23 in vendored tiberius; form choice SQL Server login / Windows (NTLM) with DOMAIN\user hint; export/import keeps it; live NTLM attempt against local SQL refused once (overseer re-ran: green); no automatic re-login. → 6-done
