---
id: T-05
title: One tree action; trees answer for their own data
type: build
complexity: standard
depends_on: [T-04]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As the developer, I want one engine-carrying tree action and no duplicated tree data on App, so that adding a tree action is local.

## Scope

- `Tree::show(ui, &TreeCtx) -> Vec<TreeAsk>`; `TreeAction::Tree { profile_id, ask }` replaces `Explorer`, `OpenKey`, `OpenIndex`, `Kv`, `Es`
- `Explorer::databases()` and `KeyTree::kind_of(key)` replace `App.databases` and `App.key_kinds`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] `TreeAction` has one engine-carrying variant
- [ ] `App` has no `databases` and no `key_kinds`
- [ ] clicking a key still opens the command for its kind (existing test)

## Artifacts

- brief (= plan): `.kanban/briefs/T-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-05-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 09:19 kanban-flow: implement on sonnet
- 2026-11-12 09:24 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
