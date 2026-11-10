---
id: N-12
title: Store: passwords in the OS keychain
type: build
complexity: mechanical
depends_on: [N-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with client credentials, I want passwords kept in the macOS Keychain (Secret Service on Linux), so that they are encrypted by the OS and never sit in a file the app writes.

## Scope

- `src/store/secrets.rs`: `SecretError`, `set_password`, `password`, `delete_password`, one ignored round-trip test

## Out of scope

- any file storage of secrets
- a master password

## Acceptance criteria

- [x] service `mssql-ui`, account `profile-<id>`
- [x] `password` of a missing entry is `Ok(None)` (keyring `NoEntry`), not an error
- [x] `delete_password` of a missing entry is `Ok(())`
- [x] every other keyring error becomes `SecretError` with its text
- [x] an `#[ignore]` test round-trips set → get → delete → get `None` on a throwaway id (the overseer runs it; it may prompt for Keychain access)

## Artifacts

- brief (= plan): `.kanban/briefs/N-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-12-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:51 kanban-flow: implement on local
- 2026-11-10 08:58 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — ignored Keychain round-trip passes on macOS → 6-done
