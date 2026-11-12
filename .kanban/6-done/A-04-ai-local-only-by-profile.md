---
id: A-04
title: AI local-only follows the tab's profile, not the open link
type: build
complexity: standard
depends_on: [S-10]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of a protected profile, I want its rows never sent to a cloud AI provider, also after the connection closed, so that the local-only promise holds.

## Scope

- `ai_local_only` read from the stored profile of `tab.profile_id`; unknown profile → local-only (fail closed)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] test: local-only profile, run, disconnect → non-local providers are not listed and a request through one is refused
- [x] test: a tab whose profile was deleted counts as local-only

## Artifacts

- brief (= plan): `.kanban/briefs/A-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-04-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:28 kanban-flow: implement on sonnet
- 2026-11-12 09:01 kanban-flow: implement on sonnet
- 2026-11-12 09:02 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-12 overseer: merge conflict with build; steered: merge build and keep both sides.
- 2026-11-12 09:58 kanban-flow: implement on sonnet
- 2026-11-12 10:00 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
