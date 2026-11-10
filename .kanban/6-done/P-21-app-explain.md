---
id: P-21
title: App: Explain and the plan tab
type: build
complexity: standard
depends_on: [P-18, P-06, P-20]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want Ctrl+L to show the estimated plan and Ctrl+Shift+L to run with the actual plan, so that tuning is one keystroke.

## Scope

- `src/ui/app.rs`: Explain actions, plan results, tests

## Out of scope

- comparing plans (deferred)

## Acceptance criteria

- [x] `Explain` actions go through the same run gate as runs (actual plans can write); estimated plans skip the confirm dialogs
- [x] `Plan` events parse with `parse_showplan`; the results area gets a `Plan` tab next to the result tabs (selected when a plan arrives); a parse error shows in the status
- [x] the plan shows with `show_plan`, one per statement

## Artifacts

- brief (= plan): `.kanban/briefs/P-21.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-21-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 18:26 kanban-flow: implement on local
- 2026-11-10 18:37 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 19:29 overseer: functional accept — explain wiring; live plan tests green → 6-done
