---
id: S-10
title: No keychain: ask the password per session
type: build
complexity: standard
depends_on: [S-09]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user on Linux or WSL without a Secret Service, I want to connect anyway by typing the password, so that the app works there without storing secrets in a file.

## Scope

- `src/ui/app/connection.rs` + a small password dialog (new `src/ui/password_prompt.rs`)

## Out of scope

- any file-based secret store

## Acceptance criteria

- [x] when reading the keychain fails, connect opens a modal `Password for <profile>` (masked, Enter = connect, Esc = cancel) with the note `Not stored: no keychain on this system`; the password is kept in memory for this run only and used for reconnects (tested with a failing fake keychain)
- [x] saving a profile with a password while the keychain fails says `Password not stored: no keychain on this system` and saves the rest (tested)
- [x] with a working keychain nothing changes (existing tests pass)

## Artifacts

- brief (= plan): `.kanban/briefs/S-10.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-10-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:20 kanban-flow: implement on sonnet
- 2026-11-11 22:27 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (architecture)
- 2026-11-11 overseer: overrule the r2/r3 architecture finding: in egui 0.37 `Id::unique` is a deterministic hash (`Id::new` is its deprecated alias), so the modal id is stable across frames. Merged by hand.
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
