---
id: Y-42
title: Redis stream as a timeline with its consumer groups
type: build
complexity: standard
depends_on: [Y-41]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user opening a Redis stream, I want its entries newest first with the fields as columns, and its consumer groups with their pending count, so that I see whether readers keep up.

## Scope

- entries via `XREVRANGE` paged (Y-38), columns: time (from the id's ms, local), id (weak), then the union of field names in first-seen order
- under the grid a groups row from `XINFO GROUPS`: name, pending, consumers, lag (Redis ≥ 7); a group with pending > 0 is drawn as a warning pill
- click a group: `XINFO CONSUMERS k g` in the value pane (name, pending, idle)

## Out of scope

- `XREADGROUP`, acking, claiming (writes)

## Acceptance criteria

- [x] live: a stream with 3 entries (fields `type`, `order`) and a group `billing` with 1 pending shows the entries newest first, columns `time id type order`, and `billing · 1 pending`
- [x] test: an entry missing a field leaves its cell empty, not shifted
- [x] test: only `XREVRANGE`, `XINFO GROUPS`, `XINFO CONSUMERS` are sent

## Artifacts

- brief (= plan): `.kanban/briefs/Y-42.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-42-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 11:31 kanban-flow: implement on local
- 2026-11-17 11:53 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-17 overseer: merge conflict (src/ui/app/events.rs, two new filer fns side by side, Y-35 vs Y-42) resolved by keeping both; verify green.
- 2026-11-17 12:01 overseer: functional accept — functional accept: stream timeline newest first (time from id, union of fields), XINFO GROUPS row with pending warning, XINFO CONSUMERS on click; live Redis 46 green, 1937 unit green. → 6-done
