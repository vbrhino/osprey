---
id: T-11
title: apply_event moves to app/events.rs
type: build
complexity: mechanical
depends_on: [T-05, T-10]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the developer, I want event handling in its own file, so that app.rs stays the struct and the frame.

## Scope

- move `drain_events`, `apply_event`, `file_catalog`, `streaming`, `begin_set`, `add_rows`, `finish_tab`, `show_plans`, `append_rows`, `set_at` to `src/ui/app/events.rs`; no body changes

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] `app.rs` ≤ 850 lines
- [x] `git diff --stat` shows no test file
- [x] the diff is moves only

## Artifacts

- brief (= plan): `.kanban/briefs/T-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-11-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 09:35 kanban-flow: implement on sonnet
- 2026-11-12 09:37 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-12 overseer: block accepted; scope/criterion adjusted in the brief; back to implement.
- 2026-11-12 10:10 kanban-flow: implement on sonnet
- 2026-11-12 10:13 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
