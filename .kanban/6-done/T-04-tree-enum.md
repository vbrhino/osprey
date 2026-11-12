---
id: T-04
title: One Tree enum per link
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

As the developer, I want a link to hold exactly the tree of its engine, so that a fourth engine never gets a Redis key tree by accident.

## Scope

- new `src/ui/tree.rs` `enum Tree { Objects(Explorer), Keys(KeyTree), Indices(IndexTree) }` with `new(kind)`, `reset`, `apply`, `explorer_mut`/`keys_mut`/`indices_mut`
- `Link.tree` replaces the three fields

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] `conn_tree.rs` has no `Kind::` and no `caps()`
- [x] `Kind` gains an exhaustive `tree()` match used by `Tree::new`
- [x] a Redis link holds no `Explorer`
- [x] existing tree tests pass with only their constructors edited

## Artifacts

- brief (= plan): `.kanban/briefs/T-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-04-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:46 kanban-flow: implement on sonnet
- 2026-11-12 00:50 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-12 overseer: back to implement after the night run stopped (weekly usage limit at ~01:00 made workers end without a report).
- 2026-11-12 09:15 kanban-flow: implement on sonnet
- 2026-11-12 09:19 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
