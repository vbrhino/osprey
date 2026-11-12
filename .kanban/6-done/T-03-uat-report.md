---
id: T-03
title: UAT report page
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

As the owner, I want one page with every UAT scenario, its steps and screenshots, so that I review a run in a minute.

## Scope

- `tests/uat/support.rs`: `shot` appends `{scenario, step, file}` to `target/uat/steps.jsonl`; scenario drop writes pass/fail via `std::thread::panicking()`
- new `examples/uat_report.rs` → `target/uat/report.html`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] after a UAT run plus `cargo run --example uat_report` the page lists every scenario with its steps and screenshots in order
- [x] a failed scenario is marked failed and shows its last screenshot
- [x] dark page, relative image paths, opens from `file://` with no network

## Artifacts

- brief (= plan): `.kanban/briefs/T-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-03-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:45 kanban-flow: implement on sonnet
- 2026-11-12 00:50 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-12 overseer: back to implement after the night run stopped (weekly usage limit at ~01:00 made workers end without a report).
- 2026-11-12 09:10 kanban-flow: implement on sonnet
- 2026-11-12 09:15 kanban-flow: facets accept after 3 round(s) on opus; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
