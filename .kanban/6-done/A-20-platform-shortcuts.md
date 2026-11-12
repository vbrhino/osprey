---
id: A-20
title: Platform shortcuts (Cmd on macOS)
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

As a Mac user, I want Cmd+Enter, Cmd+P, Cmd+T, Cmd+W, so that the app feels native.

## Scope

- `Modifiers::COMMAND` instead of `CTRL` for app shortcuts; Cmd/Ctrl+W closes a tab; `GO <n>` repeats the batch or is refused with a clear message; completion also opens on Alt+Space (Ctrl+Space is the macOS input-source switch)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] kittest: Cmd+Enter runs, Cmd+W closes a tab (with COMMAND modifiers)
- [x] test: `GO 3` runs the batch three times or gives the message

## Artifacts

- brief (= plan): `.kanban/briefs/A-20.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-20-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:03 kanban-flow: implement on sonnet
- 2026-11-11 23:08 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
