---
id: F-15
title: STATISTICS IO/TIME summary
type: build
complexity: standard
depends_on: [S-10, T-13]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want logical reads and CPU per table after a run, so that tuning shows its effect.

## Scope

- editor toggle `IO/Time`: sends `SET STATISTICS IO, TIME ON` with the run; info messages parsed into a per-statement table with totals

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a two-table join shows two rows plus totals (parser tested on English messages)
- [x] raw messages stay available; non-English messages fall back to raw text
- [x] toggle off sends no `SET`

## Artifacts

- brief (= plan): `.kanban/briefs/F-15.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-15-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:09 kanban-flow: implement on sonnet
- 2026-11-12 00:13 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-12 overseer: block accepted (tiberius drops info/done/extra errors); depends on T-13 (vendored patch); back to implement.
- 2026-11-12 10:24 kanban-flow: implement on sonnet
- 2026-11-12 10:33 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-12 overseer: T-13 landed; signatures added to architecture (Messages); steered to merge build.
- 2026-11-12 10:34 kanban-flow: implement on sonnet
- 2026-11-12 10:36 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
