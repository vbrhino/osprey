---
id: R-14
title: Elasticsearch: read-only gate
type: build
complexity: standard
depends_on: [R-13]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of a read-only Elasticsearch connection, I want only reading requests to reach the cluster, so that I cannot change data by accident.

## Scope

- new `src/es/readonly.rs`

## Out of scope

- the worker (R-16)

## Acceptance criteria

- [x] allowed, table-driven: every endpoint of both allow lists in the architecture, with and without an index part (`/_search`, `/orders/_search`, `/orders,customers/_count`, `/shop-*/_search`), GET/HEAD/POST as the lists say; `GET /`; `GET /orders`; `GET /_cat/indices?v`; `POST /_sql?format=txt`
- [x] refused, table-driven, reason naming method and endpoint: PUT/DELETE/PATCH on anything; `POST /orders/_doc`; `POST /_bulk`; `POST /orders/_update_by_query`; `POST /orders/_delete_by_query`; `POST /_reindex`; `POST /orders/_update/1`; `GET /orders/_flush`; `POST /_refresh`; `POST /_cache/clear`; `POST /orders/_forcemerge`; `POST /orders/_close`; `POST /_async_search`; `POST /orders/_pit`; `POST /_search/scroll`; `GET /orders/_search?scroll=1m`; `POST /_sql/close`; `POST /_query/async`; `POST /orders/_mapping`; `GET /../_bulk`; `GET /orders/%5Fbulk` (percent-encoded `_bulk`)
- [x] a mutation that removes any one allow-list entry fails a test

## Artifacts

- brief (= plan): `.kanban/briefs/R-14.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-14-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 10:30 kanban-flow: implement on local
- 2026-11-11 10:39 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 11:11 overseer: functional accept — allow list matches design; encoded/double-encoded/.. /scroll/_sql/close/_query/async/uppercase all refused; follow-up: _all as index name is refused (usability) → 6-done
