---
id: R-19
title: Elasticsearch in the connections tree; index tabs
type: build
complexity: standard
depends_on: [R-17, R-18]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to browse an open Elasticsearch connection in the tree and open an index with one click, so that it works like the SQL and Redis connections.

## Scope

- `src/ui/link.rs`: `Link.indices: IndexTree`
- `src/ui/conn_tree.rs`: index tree under an open ES profile
- `src/ui/tabs.rs`: `Tab.index`, `Tabs::open_index`
- `src/ui/app/**`: routing

## Out of scope

- filtering/sorting index tabs on the server

## Acceptance criteria

- [x] an open ES profile shows its `IndexTree` in the connections tree; its `Send(cmd)` goes to that link's ES thread; `EsListed`/`EsListFailed` reach that link's tree; the tree resets on a new connection
- [x] `Open(index)` → `tabs.open_index(profile_id, index)` (reuse per profile, title = index, script `GET /<index>/_search` + body `{"size": 1000, "query": {"match_all": {}}`) and runs it
- [x] `TreeAction` gains what it needs following the existing `OpenKey` pattern (tested on the action handler)
- [x] the table of hits sorts locally on header click like any free query tab

## Artifacts

- brief (= plan): `.kanban/briefs/R-19.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-19-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 15:21 kanban-flow: implement on sonnet
- 2026-11-11 15:26 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 15:30 overseer: functional accept — UAT: index click → 1000 hits in 0,05 s → 6-done
