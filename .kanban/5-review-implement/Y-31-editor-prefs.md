---
id: Y-31
title: Editor preferences: font size, line numbers, wrap, tab width
type: build
complexity: standard
depends_on: [Y-30]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user writing SQL all day, I want to set the editor's font size, line numbers, line wrapping and tab width, so that the editor fits how I work.

## Scope

- `Preferences` ▸ `Editor`: `Font size` Small/Normal/Big (independent of Text size), `Line numbers`, `Wrap lines`, `Tab width` 2/4/8

## Out of scope

- fonts other than the bundled monospace
- per-tab settings

## Acceptance criteria

- [ ] kittest: line numbers on draws a gutter with 1..n aligned to the lines, also when lines wrap (number only on the first visual row); off draws none
- [ ] kittest: wrap off makes a long line scroll horizontally; on wraps it at the editor width
- [ ] test: Tab with width 2 inserts two spaces (and snippet Tab still expands a snippet first)
- [ ] test: Big makes the editor font larger without changing the grid or tree text
- [ ] settings round-trip and survive a restart; syntax colouring and bracket matching still work (existing editor tests pass)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-31.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-31-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "naast 'File' ook Preferences: 'Table -> View Options', 'Font -> Compact/Normal/Big', en nadenken over customization"; owner picked from the proposals: number format, date + NULL, editor settings, prod read-only by default, reconnect at start.
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 20:30 kanban-flow: implement on local
- 2026-11-16 21:30 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-16 overseer: round 1 timed out at 60 min with 2 commits, tree clean, build green; resumed in the same worktree with a continue note.
- 2026-11-16 21:31 kanban-flow: implement on local
- 2026-11-16 21:31 kanban-flow: implement on local
- 2026-11-16 22:16 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
