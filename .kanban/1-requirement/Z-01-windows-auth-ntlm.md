---
id: Z-01
title: Windows authentication (NTLM) per profile
type: backlog
complexity: standard
depends_on: [P-31]
---

## Story

As a user whose server access is granted to a domain account, I want a profile to log in with `DOMAIN\user` and its password, so that I reach servers that refuse SQL logins.

## Scope

- profile field `auth`: `sql` | `windows`; store migration, default `sql`
- worker: `AuthMethod::windows(user, password)` for `windows` (tiberius feature `sspi-rs`)
- profile form: auth choice; user hint `DOMAIN\user` for `windows`
- password stays in the keychain, as for `sql`

## Out of scope

- Kerberos / `AuthMethod::Integrated` (needs a KDC and an SPN on the real host name)
- a Windows build with single sign-on

## Acceptance criteria

- [ ] a profile saved with `auth = windows` reopens with `auth = windows`; existing profiles read as `sql`
- [ ] a `windows` profile connects with NTLM; a `sql` profile connects as before
- [ ] a failed NTLM login shows the server's error in the profile manager

## Artifacts

## Log

- 2026-11-10 overseer: nice to have, parked. Not ready: refine to `type: build` and write the brief before it can be pulled. Check the client's policy before using it against their servers.
