# Review brief Z-01 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
