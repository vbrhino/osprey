---
id: A-03
title: Detect dead connections and reconnect once
type: build
complexity: hard
tier: opus
depends_on: [A-02, A-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user whose VPN dropped or whose server restarted, I want the next run to reconnect by itself, so that I do not disconnect and connect by hand.

## Scope

- SQL and Redis workers: an IO/protocol error marks the connection dead; the next command reconnects once with the same config and restores `USE <db>` / `SELECT <n>`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] live with a killable local proxy: after the proxy dies and comes back, the next SQL run succeeds and the status said `reconnecting`
- [x] same for Redis
- [x] a reconnect that fails emits `Disconnected` with the reason; the tree reloads after a reconnect

## Artifacts

- brief (= plan): `.kanban/briefs/A-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-03-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:41 kanban-flow: implement on opus
- 2026-11-11 23:07 kanban-flow: facets accept after 2 round(s) on opus; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
