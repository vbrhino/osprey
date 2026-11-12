---
id: A-07
title: Stable keychain identity per profile
type: build
complexity: standard
depends_on: [A-04]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a new profile never to inherit an old profile's password, so that a secret is never sent to the wrong host.

## Scope

- profiles get a random UUID (store migration) used as keychain account `profile-<uuid>`; existing entries migrate on first read
- creating a profile without a password deletes any entry under its account

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] test: delete profile 3, create a new one (gets id 3) without password → connect uses an empty password
- [x] test: migration keeps an existing profile's password reachable

## Artifacts

- brief (= plan): `.kanban/briefs/A-07.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-07-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:00 kanban-flow: implement on sonnet
- 2026-11-12 10:04 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
