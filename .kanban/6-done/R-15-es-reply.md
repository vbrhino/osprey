---
id: R-15
title: Elasticsearch: responses as result sets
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

As a user, I want search hits, aggregations and cat listings as tables, so that I read Elasticsearch answers like query results.

## Scope

- new `src/es/reply.rs`
- `src/model/sort.rs`: `value_kind` knows the ES types

## Out of scope

- sending requests

## Acceptance criteria

- [x] hits: columns `_index`, `_id`, `_score`, then each `_source` leaf as a dotted column (`customer.city`) in first-seen order over the hits; arrays and objects inside arrays as compact JSON text; a missing field is NULL; `type_name` per column from its JSON values: all integers `long`, numbers `double`, strings `keyword`, booleans `boolean`, mixed `keyword`
- [x] aggregations: one set per top-level aggregation: `buckets` → `key` (`key_as_string` when present), `doc_count`, then each sub-aggregation's `value` as a column named after it; a metric aggregation → one row with its numeric fields
- [x] a top-level JSON array of objects (`_cat` with `format=json`) → one row per object, columns first-seen; ES SQL (`columns`+`rows`) and ES|QL (`columns`+`values`) → those columns with their `type` as `type_name`
- [x] anything else (e.g. `GET /`) → columns `path`, `value`, one row per leaf
- [x] `value_kind` maps the ES types of the architecture (tested)

## Artifacts

- brief (= plan): `.kanban/briefs/R-15.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-15-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 10:32 kanban-flow: implement on local
- 2026-11-11 11:07 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-11 overseer: merged by hand (es/mod.rs conflict, both sides added a pub mod); build green.
- 2026-11-11 11:11 overseer: functional accept — hits/aggs/cat/sql shaping; ES types in value_kind → 6-done
