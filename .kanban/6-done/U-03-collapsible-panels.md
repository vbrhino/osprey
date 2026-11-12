---
id: U-03
title: Connections and History/AI panels collapse and come back
type: build
complexity: standard
depends_on: [U-02]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who needs room for results, I want to fold away the connections panel and the History/AI panel and bring them back with one click, so that the editor and grid get the full width.

## Scope

- a collapse button on each side panel; a collapsed panel leaves a slim strip with an expand button (icon + accessible name `Show connections` / `Show history and AI`) that stays visible
- shortcuts: Cmd/Ctrl+B toggles connections, Cmd/Ctrl+Alt+B toggles History/AI; state kept across restarts

## Out of scope

- other panels

## Acceptance criteria

- [x] kittest: `Hide connections` collapses the left panel, `Show connections` brings it back at its old width; same for the right panel
- [x] the expand strip is visible and clickable while collapsed (UAT screenshot)
- [x] the shortcuts toggle (test); the state survives a restart (store test)

## Artifacts

- brief (= plan): `.kanban/briefs/U-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/U-03-*.md`

## Log

- 2026-11-12 `1-requirement` — from owner feedback and blocked cards on 2026-11-12.
- 2026-11-12 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-12 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 09:48 kanban-flow: implement on sonnet
- 2026-11-12 09:53 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:14 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
