---
id: T-07
title: engine::Handle<C> and one Uplink
type: build
complexity: standard
depends_on: [T-06]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the developer, I want one thread handle and one uplink for all engines, so that a new engine reuses them.

## Scope

- `pub struct Handle<C> { commands, events, cancel }`; `WorkerHandle`, `KvHandle`, `EsHandle` become aliases; one `Uplink` in `engine`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] one `struct Uplink` and one handle struct in the crate
- [x] no test edits beyond imports
- [x] the three live suites stay green

## Artifacts

- brief (= plan): `.kanban/briefs/T-07.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-07-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:01 kanban-flow: implement on sonnet
- 2026-11-12 10:05 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
