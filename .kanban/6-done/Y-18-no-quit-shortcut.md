---
id: Y-18
title: No key chord quits the app (egui's Ctrl+Q off)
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

As a user on a mis-mapped keyboard, I want no key chord to quit Osprey, so that I do not lose my work by accident.

## Scope

- egui quit_shortcuts emptied at startup

## Out of scope

- a confirm-on-close dialog

## Acceptance criteria

- [x] kittest: COMMAND+Q (logical key Q) in the App sends no ViewportCommand::Close and the app keeps drawing
- [x] test: the App's egui options have no quit shortcut

## Artifacts

- brief (= plan): `.kanban/briefs/Y-18.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-18-*.md`

## Log

- 2026-11-13 `1-requirement` — owner bug 2026-11-13 (WSL): Ctrl+physical-A arrives as Ctrl+Q (QWERTY keymap in WSLg) and egui's default quit shortcut closes the app.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 19:08 kanban-flow: implement on sonnet
- 2026-11-13 19:12 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-13 19:14 overseer: functional accept — functional accept: quit_shortcuts cleared at startup; COMMAND+Q kittest sends no Close; lib green. → 6-done
