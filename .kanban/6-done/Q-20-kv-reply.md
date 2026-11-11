---
id: Q-20
title: Redis: replies as result sets
type: build
complexity: standard
depends_on: [Q-01, Q-18]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want Redis replies shown as tables, so that a hash reads as fields and values and a sorted set as members and scores.

## Scope

- new `src/kv/reply.rs`, `src/kv/mod.rs`

## Out of scope

- the worker (Q-21)

## Acceptance criteria

- [x] scalars (bulk string, simple string, int, double, bool, verbatim) → one column `value`, one row; nil → one NULL cell; an error reply is not shaped (the worker reports it)
- [x] `HGETALL` / `CONFIG GET` (flat array or map) → columns `field`,`value`; any command with a `WITHSCORES` argument → `member`,`score`; `XRANGE`/`XREVRANGE` → `id`,`field`,`value`, one row per field
- [x] other arrays and sets → `#`,`value` (1-based); nested arrays inside a value become one line of text `[a, b]`
- [x] binary data that is not UTF-8 is shown as `\xHH` escapes, never panics
- [x] `view_command`: string GET, hash HGETALL, list `LRANGE k 0 999`, set SMEMBERS, zset `ZRANGE k 0 999 WITHSCORES`, stream `XRANGE k - + COUNT 1000`, other → `TYPE k`; the key goes through `quote_arg`

## Artifacts

- brief (= plan): `.kanban/briefs/Q-20.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-20-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 01:57 kanban-flow: implement on local
- 2026-11-11 02:12 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-11 overseer: merge conflict in `src/kv/mod.rs` (both sides added a `pub mod`) resolved; merged; build green.
- 2026-11-11 03:42 overseer: functional accept — shapes per AC incl. WITHSCORES-as-key edge; non-UTF-8 escaped → 6-done
