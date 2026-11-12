---
id: A-10
title: Elasticsearch: credentials never live in the host URL
type: build
complexity: mechanical
depends_on: [S-08]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who pasted `https://user:pass@host`, I want the password moved to the keychain, so that it is not stored or shown in plain text.

## Scope

- on save, userinfo of an http(s) host moves to user + keychain; the host is stored without it; `server_name` never contains `@`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] test with `http://u:p@h:9200`: saved host `http://h:9200`, user `u`, password in keychain
- [x] test: the DbKey server_name has no `@`

## Artifacts

- brief (= plan): `.kanban/briefs/A-10.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-10-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:43 kanban-flow: implement on sonnet
- 2026-11-11 22:48 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
