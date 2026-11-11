---
id: R-21
title: Key tree: cached children, only visible rows drawn
type: build
complexity: standard
depends_on: [R-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with a big keyspace, I want the key tree to stay smooth, so that 10 000 keys do not slow down every frame.

## Scope

- `src/ui/key_tree.rs`

## Out of scope

- other trees

## Acceptance criteria

- [x] `children(..)` is computed when a scan answer is applied (or a filter changes), cached per prefix, not every frame
- [x] a long list of rows under one node is drawn with `ScrollArea::show_rows` (or an equivalent that lays out only visible rows)
- [x] all existing key tree tests pass unchanged; a new test proves the cache is refreshed when a new scan answer for the same prefix arrives
- [x] `key_tree_10k` p95 ≤ 4 ms (baseline 19,6 ms); report before/after

## Artifacts

- brief (= plan): `.kanban/briefs/R-21.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-21-*.md`

## Log

- 2026-11-11 `1-requirement` — promoted from backlog Z-07/Z-08 after the perf baseline of 2026-11-11 showed the UI frames 1,5–5× over budget.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 11:20 kanban-flow: implement on local
- 2026-11-11 12:07 kanban-flow: facets accept after 3 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 13:06 overseer: functional accept — key_tree_10k p95 19,6 → 0,3 ms → 6-done
