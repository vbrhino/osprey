---
id: Y-43
title: A Redis folder of hashes as one table
type: build
complexity: standard
depends_on: [Y-42]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with a family of hashes (`shop:customer:*`), I want to open the folder as one table with a row per key and the fields as columns, so that I compare customers without opening fifty tabs.

## Scope

- folder context menu `Open as table` (only when the folder's loaded keys are all hashes)
- a tab: one row per key (max 200, in key order), column `key` + the union of field names; each key read with `HSCAN k 0 COUNT 100` once, pipelined in batches of 50
- keys above 200: the status says `200 of N keys`; a hash with more than 100 fields shows the first 100 and a `…` cell
- click a row's key: opens that key's own tab

## Out of scope

- sets/zsets as tables
- server-side sort or filter

## Acceptance criteria

- [x] live: `Open as table` on `shop:customer` shows 50 rows with columns `key name city`, `Klant 1`/`Antwerpen` on `shop:customer:1`
- [x] test: a folder with a string key in it offers no `Open as table`
- [x] test: 450 hash keys send 200 `HSCAN`s in 4 pipelines and nothing more

## Artifacts

- brief (= plan): `.kanban/briefs/Y-43.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-43-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 12:04 kanban-flow: implement on local
- 2026-11-17 12:40 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 12:41 overseer: functional accept — functional accept: 'Open as table' on a folder of hashes (≤200 keys, HSCAN COUNT 100 each in pipelines of 50, fields as columns, '200 of N', a row's key opens its tab); not offered with a non-hash in the folder; live Redis 51 green, 1951 unit green. → 6-done
