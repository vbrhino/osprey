---
id: Y-41
title: Each Redis type gets its own body
type: build
complexity: standard
depends_on: [Y-40]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user opening a Redis key, I want a body that fits its type, so that a ranking reads as a ranking and a single string reads as a value.

## Scope

- string: no grid; `value_view` fills the body
- hash: `field | value` grid + value pane (as Y-40)
- list: `index | value` (index weak), head to tail, + value pane
- set: `member` with the tree filter box narrowing it via `SSCAN MATCH` on the server
- zset: `# | member | score` with a score bar relative to the page's highest score
- stream: the timeline of Y-42 (until then: the paged grid)
- column headers in Dutch/English as the rest of the app (`field`, `value`, `member`, `score`, `index`)

## Out of scope

- stream groups (Y-42)
- folder table (Y-43)
- writing

## Acceptance criteria

- [x] kittest: `shop:config:feature:dark` shows `on` as a value, no grid header
- [x] kittest: `shop:leaderboard` shows `Klant 12` first with score 980 and a full bar, `Klant 48` with 512 and a bar of about half
- [x] kittest: `shop:cart:7` shows indexes 0..2 weak and `BK-001` first
- [x] live: a set of 5 000 members with filter `sess-a*` shows only matching members, fetched with `SSCAN … MATCH sess-a*`

## Artifacts

- brief (= plan): `.kanban/briefs/Y-41.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-41-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 10:21 kanban-flow: implement on local
- 2026-11-17 10:58 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (test-coverage)
- 2026-11-17 overseer: flow stopped it for "no convergence (test-coverage)": the r2/r3 re-reviews wrote no report (noreport counts as rework). r1 findings checked by hand: list kittest, zset bars, filter paths, escape case all present; verify green. Overruled and merged by the overseer (`git merge --no-ff kanban/Y-41`). Owner-facing notes accepted: member filter in the body (not the tree box), ZRANGE REV (architecture line updated).
- 2026-11-17 11:01 overseer: functional accept — functional accept: string as value, hash/list/set/zset bodies (list index weak from 0, zset highest first with score bar, set filter via SSCAN MATCH server-side); live Redis 43 green, 1899 unit green. → 6-done
