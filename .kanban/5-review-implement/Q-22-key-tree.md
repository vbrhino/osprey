---
id: Q-22
title: Redis key tree
type: build
complexity: standard
depends_on: [Q-21]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user, I want a Redis server's keys as a tree split on `:`, loaded lazily, so that I find keys in a big cache.

## Scope

- new `src/ui/key_tree.rs`, `src/ui/mod.rs`

## Out of scope

- the app (Q-23)

## Acceptance criteria

- [ ] `children(keys, "user:")` of `user:1`, `user:2:cart`, `user:2:prefs`, `order:9` → Key `1`, Folder `2` (prefix `user:2:`, count 2); folders first, then keys, each sorted
- [ ] `request(prefix)` returns `Scan` once per prefix until answered or failed (pending tracking like `Explorer::request`, tested); `apply` stores only an awaited answer
- [ ] `show`: the root lists `children(keys, "")`; a folder expands without a new scan when its prefix lies inside an already complete scan, else it scans its prefix; a key shows its type in weak text; a click on a key returns `Open(key)`; an incomplete scan shows `more keys exist — narrow the prefix`
- [ ] a filter box scans `<text>` as prefix on Enter

## Artifacts

- brief (= plan): `.kanban/briefs/Q-22.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-22-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 05:35 kanban-flow: implement on local
- 2026-11-11 06:00 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-11 overseer: WIP committed (5 compile errors); steered back with the error list.
- 2026-11-11 06:01 kanban-flow: implement on local
- 2026-11-11 06:26 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-11 overseer: round 2 timed out with code that compiles but no tests; WIP committed; steered to tests only.
- 2026-11-11 06:27 kanban-flow: implement on local
- 2026-11-11 06:52 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-11 overseer: round 3 hung in a heredoc tool call; its tests recovered from the transcript and committed; steered to one compile error.
- 2026-11-11 06:53 kanban-flow: implement on local
- 2026-11-11 07:12 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (test-coverage)
