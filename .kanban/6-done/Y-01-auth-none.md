---
id: Y-01
title: Profiles without authentication
type: build
complexity: standard
tier: sonnet
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of an Elasticsearch or Redis without authentication, I want to save and open that profile without any password or keychain, so that it connects on every system.

## Scope

- `Auth` on profiles, store migration 7
- Authentication choice in the profile form for ES and Redis
- `Auth::None` skips the credential store on connect and on save

## Out of scope

- the credential store itself (Y-02)
- SQL Server auth modes

## Acceptance criteria

- [x] test: an ES profile with `Auth::None` connects without calling `keychain.password` and without a prompt, also when the keychain fn returns an error
- [x] test: migration 7 leaves existing profiles on `Auth::Password`
- [x] kittest: choosing None in the ES form hides User and Password and saves `Auth::None`
- [x] live ES: a profile with `Auth::None` against a server without security returns `_cat/indices` (use a test that starts from the existing live_es helpers; if the test ES requires auth, assert the 401 is shown as an auth error, not a keychain error)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-01-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 from the WSL laptop (ES without password; keychain missing on WSL).
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 07:46 kanban-flow: implement on sonnet
- 2026-11-13 08:01 kanban-flow: facets accept after 2 round(s) on opus; merged; functional review: overseer
- 2026-11-13 08:34 overseer: functional accept — functional accept: Auth None/Basic/API key for ES, None/Password for Redis; None skips the credential store (kittest + live ES against a secured server: auth error, not keychain). Live test assertion fixed by overseer (008d268). 1503 unit, live SQL 105, Redis 30, ES 14, UAT 13 green. → 6-done
