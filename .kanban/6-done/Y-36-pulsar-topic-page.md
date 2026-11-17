---
id: Y-36
title: Pulsar topic page: header and overview tab
type: build
complexity: standard
depends_on: [Y-34, Y-40]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a CE developer, I want a topic to open as one page with its partitions, rates and storage on top and its subscriptions with backlog and consumers, so that I see at a glance whether a consumer keeps up.

## Scope

- `Open` on a topic (tree click) opens a topic tab: the Y-37 strip with the request, a header (topic name, `N partitions`, rate in/out, storage, schema type) and sub-tabs `Overview` · `Messages` · `Schema`
- Overview: subscriptions table `subscription | type | consumers | backlog | rate out` with a backlog bar relative to the largest backlog; a subscription with backlog > 0 and 0 consumers is a warning
- one `stats` GET (partitioned: `partitioned-stats`) on open and on `Refresh`; the status shows the time of the stats
- the tree's `Stats` menu item opens this tab on Overview

## Out of scope

- Messages tab (Y-35)
- Schema tab and decoding (Y-47)
- auto refresh (PX1 not chosen)

## Acceptance criteria

- [x] live: a local topic with subscriptions `s1` (1 consumer-less, backlog 5 after the test publishes 5) shows `s1 · Exclusive/Shared · 0 · 5` with a warning
- [x] live: a 3-partition topic shows `3 partitions` and sums rates across partitions
- [x] test: open sends exactly one stats GET, without query parameters; Refresh one more

## Artifacts

- brief (= plan): `.kanban/briefs/Y-36.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-36-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 07:58 kanban-flow: implement on local
- 2026-11-17 08:22 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-17 08:41 overseer: functional accept — functional accept: topic tab with header (partitions, rates, storage, schema type), sub-tabs Overview/Messages/Schema, subscriptions with backlog bar and an unread-backlog warning, one stats GET per open/refresh, partitioned sums; live Pulsar 10 green, 1882 unit green. → 6-done
