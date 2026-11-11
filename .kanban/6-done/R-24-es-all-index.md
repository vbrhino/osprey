---
id: R-24
title: ES gate: `_all` is an index name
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

As a user, I want `GET /_all/_search` and `GET /_all/_mapping` to work on a read-only connection, so that searching every index is possible.

## Scope

- `src/es/readonly.rs`

## Out of scope

- any other endpoint

## Acceptance criteria

- [x] a leading `_all` segment counts as an index name: `GET /_all/_search`, `POST /_all/_count`, `GET /_all/_mapping` pass; `POST /_all/_bulk`, `POST /_all/_update_by_query` and `DELETE /_all` stay refused (table tests)
- [x] `GET /_all` (index info) passes; `POST /_all` refused

## Artifacts

- brief (= plan): `.kanban/briefs/R-24.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-24-*.md`

## Log

- 2026-11-11 `1-requirement` — follow-up from the functional review of R-14.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 14:14 kanban-flow: implement on local
- 2026-11-11 14:18 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 14:50 overseer: functional accept — _all as index name → 6-done
