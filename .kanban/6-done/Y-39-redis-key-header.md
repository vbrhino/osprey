---
id: Y-39
title: Redis key header: type, size, TTL, memory, encoding
type: build
complexity: standard
depends_on: [Y-38]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user opening a Redis key, I want its type, length, TTL, memory and encoding above the value, so that I see at a glance how big and how long-lived it is.

## Scope

- a header row under the strip: key glyph + key name, then pills: type (glyph in its tone), length (`2 fields`, `3 items`, `118 B`), TTL (`no TTL` or a live countdown `expires in 4m 12s` computed from `PTTL` and the open time, no polling), `MEMORY USAGE` (human bytes), `OBJECT ENCODING` (weak)
- the four reads go in one pipeline when the key opens and on Refresh
- a read the login may not run (`NOPERM`) shows its pill as `n/a` and does not fail the others

## Out of scope

- per-type body (Y-41)

## Acceptance criteria

- [x] live: `shop:customer:1` shows `hash`, `2 fields`, `no TTL`, a byte size and `listpack`
- [x] live: a key the test sets with `PX 60000` shows `expires in` with a value between 50 s and 60 s
- [x] test: a `NOPERM` reply to `MEMORY USAGE` gives `n/a` for that pill only
- [x] test: the header asks once per open/refresh, never per frame

## Artifacts

- brief (= plan): `.kanban/briefs/Y-39.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-39-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 01:26 kanban-flow: implement on local
- 2026-11-17 01:51 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 02:00 overseer: functional accept — functional accept: key header (type, length in the type's unit, TTL countdown from one PTTL, MEMORY USAGE, OBJECT ENCODING) as one pipeline per open/refresh, NOPERM costs only its own pill; live Redis 42 green, 1843 unit green. → 6-done
