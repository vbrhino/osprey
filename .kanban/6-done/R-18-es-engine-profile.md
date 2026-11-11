---
id: R-18
title: Elasticsearch as an engine and a profile kind
type: build
complexity: hard
tier: opus
depends_on: [R-12, R-16]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to create an Elasticsearch connection and run console requests on it, with read-only enforced, so that ES is a first-class engine.

## Scope

- `src/engine/mod.rs`: `Kind::Elastic`
- `src/ui/link.rs`: `Backend::Es`
- app spawner for ES threads (`App::new`/`with_env`/`with_worker` shim)
- `src/ui/profiles.rs`: form for ES

## Out of scope

- tree and index tabs (R-19)

## Acceptance criteria

- [x] `Kind::Elastic`: label `elasticsearch`, display `Elasticsearch`, port 9200, caps all false, `check_read_only` = `es::console::parse_console` then `es::readonly::check_read_only` per request (text that does not parse counts as a write); `ALL` has three kinds; the store reads and writes `elasticsearch`
- [x] `Backend::Es(EsHandle)` answers every verb; a connected ES link runs a tab's script through the normal run gate (read-only refusal opens the override dialog as for SQL — tested with a fake ES handle)
- [x] the profile form offers the three kinds from `Kind::ALL`; for ES the labels read `Host or URL`, `Default index (optional)`, `User (empty = API key in password)`; switching kind moves a default port to `Kind::default_port`
- [x] the editor hint for an ES tab reads `GET /index/_search — Ctrl+Enter or Run`
- [x] history records ES scripts under the ES `DbKey`

## Artifacts

- brief (= plan): `.kanban/briefs/R-18.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-18-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 overseer: tier pinned to opus (owner: Claude takes what the local model is not expected to do).
- 2026-11-11 15:14 kanban-flow: implement on opus
- 2026-11-11 15:21 kanban-flow: facets accept after 1 round(s) on opus; merged; functional review: overseer
- 2026-11-11 15:30 overseer: functional accept — UAT: ES profile, read-only refuses DELETE /index → 6-done
