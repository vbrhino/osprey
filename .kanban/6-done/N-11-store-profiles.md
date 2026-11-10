---
id: N-11
title: Store: connection profiles without passwords
type: build
complexity: standard
depends_on: [N-10, N-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with credentials for several clients and environments, I want my connection profiles saved by folder and environment, so that I pick a connection instead of typing it, and no password ever lands in the file.

## Scope

- `src/store/profiles.rs`: `Environment`, `Profile`, the three `Store` methods, tests

## Out of scope

- passwords (N-12)
- UI (N-17)

## Acceptance criteria

- [x] `save_profile` with `id: None` inserts and returns the new id; with `Some(id)` updates that row and returns it
- [x] the password is never written: after saving a profile whose `cfg.password` is `secret`, no column of the file contains `secret`, and `profiles()` returns it empty
- [x] `profiles()` round-trips every other field (folder, name, environment, host, port, database `None` and `Some`, user, trust_cert, encrypt, read_only)
- [x] `profiles()` is ordered by folder, then environment (`Local` … `Production`), then name
- [x] `Environment::label` / `parse` round-trip the five labels `local dev tst acc prod`; an unknown label in the file loads as `Production` (the safe guess)
- [x] `delete_profile` removes the row; deleting a missing id is Ok

## Artifacts

- brief (= plan): `.kanban/briefs/N-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-11-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:40 kanban-flow: implement on local
- 2026-11-10 08:51 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
