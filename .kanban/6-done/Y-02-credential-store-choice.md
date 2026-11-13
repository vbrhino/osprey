---
id: Y-02
title: Credential store choice and encrypted vault
type: build
complexity: hard
tier: opus
depends_on: [Y-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user on WSL or another system without a usable OS keychain, I want Osprey to store my passwords in an encrypted vault I unlock once per session, chosen in a welcome dialog, so that my passwords are kept safely without a keychain.

## Scope

- `secret_store` setting: os / vault / session
- encrypted vault file (Argon2id + XChaCha20-Poly1305)
- welcome dialog on first start and in Settings
- unlock modal, reset, change master password
- moving passwords when switching store

## Out of scope

- profile and connection behaviour beyond asking the chosen store
- syncing the vault between machines

## Acceptance criteria

- [x] test: a vault written with master password A opens with A and returns every password; with B it fails with 'wrong master password' and leaves the file unchanged
- [x] test: two writes of the same map produce different ciphertexts (fresh nonce) and the file never holds a password in plain text (grep the bytes)
- [x] test: a write that fails halfway (temp dir made read-only before rename) leaves the previous vault readable
- [x] test: switching os -> vault moves every profile password and deletes them from the old store only after all writes succeed; a failing write leaves the old store complete
- [x] kittest: first start without `secret_store` shows the welcome dialog; with the OS probe failing, `vault` is preselected
- [x] kittest: connecting a password profile with `vault` and a locked vault shows the unlock modal; Cancel stops the connect
- [x] no password, master password or key appears in any `Debug` output (test the Debug of the vault and settings types)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-02-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 from the WSL laptop (ES without password; keychain missing on WSL).
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 08:01 kanban-flow: implement on opus
- 2026-11-13 08:26 kanban-flow: facets accept after 2 round(s) on opus; merged; functional review: overseer
- 2026-11-13 08:34 overseer: functional accept — functional accept: welcome dialog seen in UAT render (OS keychain preselected when available, vault asks master password twice); vault Argon2id 64 MiB/t3 + XChaCha20-Poly1305, atomic write, Debug redacted. Real-WSL check pending until the owner's laptop is back on the home network. → 6-done
