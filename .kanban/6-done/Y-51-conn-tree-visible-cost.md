---
id: Y-51
title: Connection tree costs what is visible
type: build
complexity: standard
depends_on: [Y-50]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with hundreds of saved connections, I want the left panel to cost nothing extra per frame, so that the window stays light.

## Scope

- the grouped/sorted profile list (`profiles::grouped` via `listed`) is built when the profiles or the filter change, cached on the tree, not per frame
- rows outside the panel viewport are not laid out (`show_rows`/fixed heights as the object tree does)

## Out of scope

- the object tree under a connection
- tab bar (Y-52)

## Acceptance criteria

- [x] perf: idle frame with 1 000 profiles p95 ≤ 1 ms (today 3.85 ms)
- [x] test: the list is rebuilt once after an edit and zero times over 10 idle frames (counter)
- [x] kittest: a profile scrolled into view, the filter, folders and the Y-16 tests behave as before

## Artifacts

- brief (= plan): `.kanban/briefs/Y-51.md`
- design: `.kanban/architecture.md` (section "Performance rules")
- report: `~/Agent/ce/mssql-ui/perf-round.md`
- reports: `.kanban/reports/Y-51-*.md`

## Log

- 2026-11-17 `1-requirement` — Y-48 performance round (`~/Agent/ce/mssql-ui/perf-round.md`), owner 2026-11-16: "ook eens een performantie review ronde houden als refinement" (many connections, clean-up).
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 16:07 kanban-flow: implement on local
- 2026-11-17 16:43 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 17:01 overseer: functional accept — functional accept: profile list built on change (not per frame), rows outside the viewport not laid out; measured by the overseer: idle frame with 1 000 profiles p95 0.19 ms (was 3.85 ms), first frame 0.19 ms; 2010 unit green. → 6-done
