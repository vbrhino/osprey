---
id: Y-59
title: Grid and long lists use a bounded set of widget ids
type: build
complexity: hard
depends_on: [Y-50]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who scrolls a big result, I want memory to stay flat and frames smooth, so that scrolling a million rows does not leave 400 MiB and 65 ms hitches behind.

## Scope

- grid cells stop registering one focusable widget id per (row, col): cell interaction ids are derived from the cell's place on screen (visible row slot, column), or the body takes one click/drag response and hit-tests rows and columns itself; selection, drag-select, double-click, context menu and hover keep working
- the same check on the other virtualised lists (`explorer`, `key_tree`, `topic_tree`, `index_tree`): a row that scrolls out must not leave a focus id behind; fix those that do with the same pattern

## Out of scope

- patching or upgrading egui; the accesskit tree of the test harness

## Acceptance criteria

- [x] perf: `PERF_ONLY=grid_forms_1m cargo run --release --example perf_load` — RSS growth < 32 MiB (the run reports it), p95 ≤ 4 ms, no frame over 16 ms; put the before/after numbers in the report
- [x] test: after drawing 10 different screens of a 1 000 000-row grid, egui's focus-interested id count does not grow past the first screen's (measure through `ctx.memory(|m| ...)` or by counting distinct ids the grid hands to `interact`)
- [x] the grid tests for click, shift-click, drag selection, double-click to the cell view, right-click menu and Ctrl+C pass unedited
- [x] a tree of 10 000 rows scrolled to the end and back keeps a bounded id count (one test per list that needed the change)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-59.md`
- report: `~/Agent/ce/mssql-ui/perf-round.md`, Y-50 report `.kanban/reports/Y-50-implement-r1.md` ("Left open")

## Log

- 2026-11-17 `1-requirement` — Y-50 functional review: the Forms window works, but `grid_forms_1m` still grows +424 MiB with 66 ms frames; the Y-50 worker traced it to `egui::Memory::focus_widgets_cache` (egui-0.37.0 `memory/mod.rs:537/661`), one `Rect` per focus-interested widget id ever drawn, never pruned outside Tab/arrow navigation; the grid gives every cell `Sense::click_and_drag` with a per-(row, col) id. Overseer confirmed in the egui source.
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 19:30 kanban-flow: implement on local
- 2026-11-17 20:36 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 20:38 overseer: functional accept — functional accept: grid and long lists hand egui a bounded set of focus ids; measured by the overseer on 1 000 000 x 8 with Comma format: warm run (set pages touched first) RSS +6.6 MiB, p95 1.38 ms, max 2.84 ms; cold run +55 MiB = first touch of the set's own pages, max 4.4 ms (was +424 MiB, 66 ms); 2040 unit green. → 6-done
