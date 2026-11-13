---
id: Y-04
title: Test connection button in the profile form
type: build
complexity: standard
tier: sonnet
depends_on: [Y-01, Y-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user creating or editing a connection, I want to test it before saving, so that I know the details are right.

## Scope

- Test connection button in the profile form
- off-thread single connection test per engine
- result line with version and time or the error

## Out of scope

- changing how saved profiles connect
- credential store changes

## Acceptance criteria

- [x] live SQL: Test connection with the test server's details shows 'Connected:' and the SQL Server version, nothing saved to the store
- [x] live SQL: a wrong password shows the login error, the form stays open with its values
- [x] live Redis and live ES: Test connection shows the server version
- [x] kittest: editing a field after a result clears it; closing the form while a test runs does not crash or show a stale result later
- [x] test: with an empty password field on a saved profile the stored password is used; with Auth::None no credential store call is made

## Artifacts

- brief (= plan): `.kanban/briefs/Y-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-04-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13: Enter in the password prompt does nothing; test connection is a must.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 08:42 kanban-flow: implement on sonnet
- 2026-11-13 08:55 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-13 08:58 overseer: functional accept — functional accept: Test connection in the profile form, off-thread one-shot per engine (SQL @@VERSION, Redis PING/INFO, ES GET /), 'Connected: <version>, <ms> ms' or the connect error; live SQL 106, Redis 31, ES 15, 1524 unit, UAT 13 green. → 6-done
