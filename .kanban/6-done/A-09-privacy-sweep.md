---
id: A-09
title: Privacy sweep: Redis secrets, AI context, history retention
type: build
complexity: standard
depends_on: [A-08]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want secrets masked and my history bounded, so that the tool never shows or keeps more than it must.

## Scope

- Redis `CONFIG GET` masks values of `requirepass`, `masterauth`, `*password*` as `***`
- per AI provider: include server name and last error text yes/no (default no for non-local)
- history retention setting (days, default 90) pruning on start

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] live: `CONFIG GET requirepass` on a read-only profile shows `***`
- [x] test: a non-local provider prompt carries no server name or error text by default
- [x] test: entries older than the retention are pruned

## Artifacts

- brief (= plan): `.kanban/briefs/A-09.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-09-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:13 kanban-flow: implement on sonnet
- 2026-11-12 10:22 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
