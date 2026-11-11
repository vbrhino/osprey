---
id: Z-08
title: Grid draws only visible columns and cuts long cells
type: backlog
complexity: standard
depends_on: []
---

## Story

As a user of wide tables and big JSON cells, I want scrolling to stay smooth, so that 200 columns or MB-sized cells do not stutter.

## Scope

- virtualize columns; display text cut to ~256 chars / first line (the cell viewer shows all)

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] `grid_wide_scroll` and `grid_big_cells` in `perf_frames` within budget
- [ ] behaviour unchanged unless the story says otherwise; all tests green

## Log

- 2026-11-11 `1-requirement` — parked from the modularity/performance review of 2026-11-11; the owner decides.
