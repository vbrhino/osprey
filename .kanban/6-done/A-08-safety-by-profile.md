---
id: A-08
title: Safety settings keyed by profile
type: build
complexity: standard
depends_on: [A-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with dev and prod containers that share a server name, I want confirm-before-write per profile, so that switching it off on dev never switches it off on prod.

## Scope

- `db_settings` keyed by (profile_id, database) with migration; for Acceptance/Production the effective value is stored OR the environment default
- confirm is judged on the database each statement runs in (after `USE`)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] test: two profiles with the same ServerName do not share the setting
- [x] test: `USE other; DELETE …` uses `other`'s setting
- [x] history and favourites may stay server-keyed (note it in the report)

## Artifacts

- brief (= plan): `.kanban/briefs/A-08.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-08-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:04 kanban-flow: implement on sonnet
- 2026-11-12 10:13 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
