---
id: P-20
title: Plan view: operator tree with cost bars
type: build
complexity: standard
depends_on: [P-19]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a readable plan tree with the expensive operators standing out, so that I see at a glance what to fix.

## Scope

- `src/ui/plan_view.rs`: `show_plan`, `cost_share`, tests

## Out of scope

- a graphical plan diagram (later)

## Acceptance criteria

- [x] `cost_share` = own_cost / total, clamped to 0..=1; total 0 → 0
- [x] `show_plan`: the statement (first line, hover full), then a collapsing tree, all open; each node: op (logical in weak text when it differs), object, `est rows` / `actual rows` (actual in red when > 10× or < 0.1× the estimate), a cost bar with %; nodes ≥ 25% in bold; warnings as ⚠ with text

## Artifacts

- brief (= plan): `.kanban/briefs/P-20.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-20-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 16:42 kanban-flow: implement on local
- 2026-11-10 17:11 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 19:29 overseer: functional accept — plan view; unit tests green → 6-done
