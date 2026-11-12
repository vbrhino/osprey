---
id: A-01
title: Redis over TLS works; a dead worker thread is reported
type: build
complexity: standard
tier: opus
depends_on: [S-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of a hosted Redis over TLS, I want to connect, and when a connection thread dies, I want to be told, so that a link never hangs on connecting.

## Scope

- one rustls `CryptoProvider` installed at start (before any thread)
- a closed event channel of a link becomes "connection thread stopped" on that link and its tabs

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a `rediss://` connect (TLS profile against a TLS-less server is fine: it must end in `ConnectFailed`) never panics the thread (test)
- [x] a link whose worker thread ended shows `connection thread stopped` and its running tab fails (test with a dropped fake handle)
- [x] SQL TLS and ES https keep working (live suites green)

## Artifacts

- brief (= plan): `.kanban/briefs/A-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-01-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:28 kanban-flow: implement on opus
- 2026-11-11 22:41 kanban-flow: facets accept after 2 round(s) on opus; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
