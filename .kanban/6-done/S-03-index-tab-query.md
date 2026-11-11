---
id: S-03
title: Index tabs hold an IndexQuery; the tree knows fields
type: build
complexity: standard
depends_on: [S-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want an index tab to remember its search, filters and order, so that refining a search is quick.

## Scope

- `src/ui/tabs.rs`: `Tab.index: Option<IndexQuery>`, `open_index` builds `IndexQuery::new`, an edited editor text detaches the tab (as table tabs)
- `src/ui/index_tree.rs`: `fields(index)`

## Out of scope

- app wiring (S-04)

## Acceptance criteria

- [x] `open_index(p, "orders")` → tab titled `orders` with editor text = `IndexQuery::new("orders").console(&empty)` and `index == Some(query)`; reopening focuses it and keeps search/filters/order
- [x] when the editor text differs from the query's console text after a frame, `index` becomes None (tested like the table tab case)
- [x] `IndexTree::fields("orders")` returns the loaded field items (dotted names, type in `detail`) after their `EsListed`, None before

## Artifacts

- brief (= plan): `.kanban/briefs/S-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-03-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 21:37 kanban-flow: implement on sonnet
- 2026-11-11 21:45 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
