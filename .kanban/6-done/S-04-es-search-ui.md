---
id: S-04
title: Elasticsearch index tabs: search box, chips, sort
type: build
complexity: hard
tier: opus
depends_on: [S-01, S-02, S-03, S-05]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who is no Elasticsearch expert, I want to search an index by typing words and clicking filters, so that I find documents without writing a query.

## Scope

- `src/ui/app/**`: index tabs show the filter bar with the search box; actions build and run the request

## Out of scope

- aggregations UI
- saving searches

## Acceptance criteria

- [x] opening an index asks `ListFields` for it when the tree has no fields yet; chips use the mapping type (`operators`)
- [x] search box + Enter, or Apply: the editor gets `query.console(types)` and it runs; a translator error shows in the status line and sends nothing (tested)
- [x] header click on an index tab cycles the server order and re-runs; on a text field without keyword the status says so (tested)
- [x] header menu `Filter on column` adds a chip with the type's default operator and focuses it; cell menu Filter on this value / Exclude add Equals / NotEquals and run (tested with a fake ES handle)
- [x] a UAT scenario `finding_paid_orders_of_one_customer_without_a_query`: open `shop-orders-2026`, add chip `customer_id = 42` and `status` = `paid`, Apply → the status shows the hit count and every visible `status` cell reads `paid`; then type `Gent` in the search box of `shop-customers` → only customers in Gent

## Artifacts

- brief (= plan): `.kanban/briefs/S-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-04-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 21:45 kanban-flow: implement on opus
- 2026-11-11 22:13 kanban-flow: facets accept after 2 round(s) on opus; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
