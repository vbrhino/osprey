---
id: T-13
title: Patched tiberius: info messages, done counts, all errors
type: build
complexity: hard
tier: opus
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want PRINT output, row counts and every error of a batch, so that the app can show what a script did.

## Scope

- vendor `tiberius 0.13.0` under `vendor/tiberius` with a minimal patch, wired with `[patch.crates-io]` in `Cargo.toml`: `QueryItem` (or a side channel on `QueryStream`) yields `Info` messages and `Done*` row counts; errors after the first are kept
- a `vendor/tiberius/PATCH.md`-free approach: the diff is described in the crate's top-level doc comment and in `.kanban/architecture.md` Libraries

## Out of scope

- using the messages in the UI (A-13, F-15)

## Acceptance criteria

- [x] a live test on 14330 (`tests/live.rs`): `PRINT 'hello'; SELECT 1; UPDATE ... ` on a temp table yields the info message, the row, and the done count, in order
- [x] two errors in one batch are both reported
- [x] the diff against upstream 0.13.0 is small and listed (report `git diff --stat` of the vendor dir against the pristine copy)
- [x] all existing tests green

## Artifacts

- brief (= plan): `.kanban/briefs/T-13.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-13-*.md`

## Log

- 2026-11-12 `1-requirement` — from owner feedback and blocked cards on 2026-11-12.
- 2026-11-12 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-12 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 09:31 kanban-flow: implement on opus
- 2026-11-12 09:48 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-12 overseer: merge conflict with build; steered: merge build and keep both sides.
- 2026-11-12 10:20 kanban-flow: implement on opus
- 2026-11-12 10:23 kanban-flow: facets accept after 1 round(s) on opus; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
