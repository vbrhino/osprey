---
id: A-14
title: No client or personal names in the code
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the owner, I want the code free of my client's and my own names, so that it can be published.

## Scope

- test profile names and fixtures renamed (`<client>` → `Shop`, `Rhino` → a neutral name); `examples/seed_fixtures.rs` comments without the owner's tunnel port story; AI runner tests gated per OS where unix-only

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] `git grep -il '<client>\|<system>\|<owner>\|/Users/' -- src tests examples assets Cargo.toml` is empty
- [x] all tests green

## Artifacts

- brief (= plan): `.kanban/briefs/A-14.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-14-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:50 kanban-flow: implement on sonnet
- 2026-11-11 22:52 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
