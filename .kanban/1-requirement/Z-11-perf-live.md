---
id: Z-11
title: Performance suite: live scenarios
type: backlog
complexity: standard
depends_on: []
---

## Story

As the owner, I want end-to-end numbers against real servers, so that I see time to first row and rows/s per engine.

## Scope

- SQL 66k and 1M rows (time to first row, total, rows/s); Redis SCAN of 100k keys; ES search of 10k hits; 5 links streaming at once (UI frame p99)

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] same output format as `perf_core`; loopback-only guard
- [ ] behaviour unchanged unless the story says otherwise; all tests green

## Log

- 2026-11-11 `1-requirement` — parked from the modularity/performance review of 2026-11-11; the owner decides.
