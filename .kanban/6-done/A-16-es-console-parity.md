---
id: A-16
title: ES console parity
type: build
complexity: standard
depends_on: [A-10]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user pasting from Kibana, I want what works there to work here, so that I do not rewrite requests.

## Scope

- path percent-encoded as UTF-8; `"""` triple-quoted strings and indented request lines accepted; index counts from one call; per-request timeout setting and cancel that aborts the socket

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] live: `GET /индекс/_search` reaches the index name intact (create a test index)
- [x] test: a body with `"""multi
line"""` parses
- [x] test: `  GET /_cat/health` is a request line
- [x] test: list_indices sends one count request for N indices

## Artifacts

- brief (= plan): `.kanban/briefs/A-16.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-16-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:56 kanban-flow: implement on sonnet
- 2026-11-11 23:03 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
