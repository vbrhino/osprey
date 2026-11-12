---
id: T-09
title: Perf: hermetic app-frame and editor scenarios
type: build
complexity: standard
depends_on: [S-10]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As the owner, I want the full app frame and the editor measured, so that streaming and typing regressions show.

## Scope

- `examples/perf_frames.rs`: `app_stream_5_links`, `app_idle_1m`, `editor_type_5k` on fake handles; `src/ui/app.rs`: `#[doc(hidden)] pub fn with_spawners` wrapping `with_worker`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] same JSON line format; no network and no store outside a temp dir
- [ ] baseline line per scenario appended under `~/Agent/ce/mssql-ui/perf/`
- [ ] any scenario over 16 ms p95 is reported (no fix here)

## Artifacts

- brief (= plan): `.kanban/briefs/T-09.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-09-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:52 kanban-flow: implement on sonnet
- 2026-11-12 00:57 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-12 overseer: back to implement after the night run stopped (weekly usage limit at ~01:00 made workers end without a report).
- 2026-11-12 09:24 kanban-flow: implement on sonnet
- 2026-11-12 09:30 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
