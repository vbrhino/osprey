---
id: Y-16
title: Left panel: one scroll area over the full height, visible scroll sign
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with many objects, indices or keys, I want the left panel to use its full height and show that more follows, so that nothing seems missing.

## Scope

- no nested vertical scroll areas in the left panel
- virtualised lists stay virtualised
- solid scroll bar and edge fade/hint

## Out of scope

- tree contents and actions

## Acceptance criteria

- [x] kittest: an open SQL connection with 200 tables in a 800 px window shows rows down to the panel's bottom edge (last visible row bottom within one row height of the panel bottom)
- [x] kittest: the same for 5,000 ES indices and 100,000 Redis keys; a frame with 100,000 keys draws in under 50 ms in a release-like test or stays virtualised (rows drawn < 200)
- [x] kittest: with more rows than fit, a scroll bar is drawn without hovering and the bottom hint is present; scrolled to the end, the bottom hint is gone
- [x] UAT render shows the index tree reaching the panel bottom (overseer checks the PNG)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-16.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-16-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 (WSL): left panel list cut at a fixed height; TLS checkbox for Redis not findable.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 18:51 kanban-flow: implement on sonnet
- 2026-11-13 18:59 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-13 19:09 overseer: functional accept — functional accept: one panel scroll area, trees virtualise against the clip rect (no nested ScrollArea), solid bar + top/bottom caret hints; lib 1592 + UAT 13 green (serial). → 6-done
