---
id: Y-38
title: Redis keys load in pages, never unbounded
type: build
complexity: standard
depends_on: [Y-37]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user on a shared production Redis, I want opening a big key to read it in pages, so that Osprey never blocks the server the way `HGETALL` on a million fields does.

## Scope

- `view_command` becomes paged: hash `HSCAN k 0 COUNT 1000`, set `SSCAN k 0 COUNT 1000`, zset `ZRANGE k 0 999 WITHSCORES` (index window), list `LRANGE k 0 999`, stream `XREVRANGE k + - COUNT 1000`
- a string: `STRLEN` first; ≤ 1 MiB → `GET`; larger → `GETRANGE k 0 1048575` and the status says `first 1 MiB of <size>`
- `Load more` under the grid continues from the cursor (SCAN types) or the next window (list, zset, stream); it appends to the same result set
- the status line says `<shown> of <total>` with the total from `HLEN`/`SCARD`/`ZCARD`/`LLEN`/`XLEN`

## Out of scope

- the key header (Y-39)
- per-type looks (Y-41)

## Acceptance criteria

- [x] test: `view_command` for each type gives the paged command above; nothing sends `HGETALL`, `SMEMBERS` or an unbounded `GET`
- [x] live: a hash of 2 500 fields made by the test shows 1 000-ish rows (HSCAN COUNT is a hint: assert ≥ 1 and that `Load more` until the cursor is 0 yields all 2 500 distinct fields exactly once)
- [x] live: a 3 MiB string shows its first 1 MiB and the status names 3 MiB
- [x] live: a list of 2 500 shows 1 000, `Load more` twice reaches 2 500 and the button disappears
- [x] the read-only gate still classifies every command used as a read (they are on the list)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-38.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-38-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 00:48 kanban-flow: implement on local
- 2026-11-17 01:26 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 01:40 overseer: functional accept — functional accept: key reads paged (HSCAN/SSCAN COUNT 1000, LRANGE/ZRANGE windows, XREVRANGE, STRLEN then GET <= 1 MiB else GETRANGE), Load more until the cursor ends, '<shown> of <total>'; live Redis 38 green (2 500-field hash, 3 MiB string, big list/set/zset/stream), 1833 unit green. → 6-done
