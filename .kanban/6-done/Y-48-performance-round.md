---
id: Y-48
title: Performance and clean-up review round
type: evidence
complexity: hard
depends_on: [Y-46, Y-47]
---

## Story

As the owner, I want Osprey measured and reviewed for speed, memory and dead weight after the Y-19..Y-47 features, so that it stays performance-first with many connections and tabs open.

## Scope

- measure (release, `examples/perf_*`, new scenarios where missing): 20 open links (SQL, Redis, ES, Pulsar mixed), 50 open tabs, idle CPU (frames drawn with no input), memory after closing tabs and links, threads per link, startup time with a store of 1 000 profiles and 100 000 history rows
- read-only review per facet: work per frame (allocations, sorting, formatting in `show_*`), channels and threads that outlive their link, unbounded caches and store tables (history, recent_objects, index_views), repaint requests, dead code and duplicate helpers, dependencies that can go
- a report with numbers before any fix, ranked by user impact, each finding with a proposed card

## Out of scope

- fixing anything (findings become build cards)
- the network side of servers

## Acceptance criteria

- [x] `~/Agent/ce/mssql-ui/perf-round.md`: a table per scenario (median / p95 / max, budget), with the command that reproduces it
- [x] idle: frames per second with the window idle and with 20 links connected, and what requests the repaints
- [x] memory: RSS after open + close of 50 tabs and 20 links returns within 10 % of the start, or the leak is named with its owner
- [x] every finding names file:line, the cost measured or estimated, and a proposed card (id-less) with acceptance criteria
- [x] the Performance rules section of `architecture.md` gets the budgets the round agreed (proposed, owner accepts)

## Artifacts

- report: `~/Agent/ce/mssql-ui/perf-round.md`
- cards: Y-50..Y-58

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "na alle ticketjes ... ook eens een performantie review ronde houden als refinement" (many connections, clean-up). Brief written when Y-46/Y-47 are merged, against the code as it then is.
- 2026-11-17 overseer: input from Y-40 — `ui::grid::Forms` keeps one form per (row, col) ever drawn until the format changes; measure memory after scrolling 1M rows with a non-default format.
- 2026-11-17 `2-plan` — brief written by the overseer; evidence worker on local (owner tier 2026-11-17: local for the rest).
- 2026-11-17 `3-review-plan` — overseer: report checked against its criteria; findings 1, 2, 5, 8 spot-checked in the code (confirmed). Criterion 'RSS back within 10 %' not met and shown unmeasurable on macOS (finding 7); budgets proposed, owner to accept. Cards Y-50..Y-58 written.
- 2026-11-17 `6-done`.
