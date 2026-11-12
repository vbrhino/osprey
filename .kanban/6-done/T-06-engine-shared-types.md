---
id: T-06
title: Neutral home for Event, Item, Refused
type: build
complexity: mechanical
depends_on: [S-10]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the developer, I want engines to depend on `engine::*`, not on the SQL modules, so that each engine stands alone.

## Scope

- new `src/engine/event.rs`: `Event`, `Item`, `Refused` move there; re-exports at the old paths; `kv` and `es` import from `crate::engine`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] `grep -rn 'crate::db\|crate::sql' src/kv src/es` is empty
- [x] no file under `tests/`, `examples/` or `src/ui/app/tests/` changes
- [x] `.kanban/architecture.md` module tree updated

## Artifacts

- brief (= plan): `.kanban/briefs/T-06.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-06-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:50 kanban-flow: implement on sonnet
- 2026-11-12 00:54 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-12 overseer: back to implement after the night run stopped (weekly usage limit at ~01:00 made workers end without a report).
- 2026-11-12 09:17 kanban-flow: implement on sonnet
- 2026-11-12 09:19 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-12 overseer: block accepted; scope/criterion adjusted in the brief; back to implement.
- 2026-11-12 09:58 kanban-flow: implement on sonnet
- 2026-11-12 10:01 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
