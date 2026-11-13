---
id: Y-10
title: Readable connect-timeout message (Redis TLS hint)
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user whose connection gets no answer, I want to be told it timed out and what to check, so that I can fix the profile.

## Scope

- timeout errors mapped to a readable message with host, port, seconds
- Redis: TLS hint with the profile's TLS flag
- same mapping for SQL and ES timeouts

## Out of scope

- changing timeouts
- auto-detecting TLS

## Acceptance criteria

- [x] test: a Redis server that accepts TCP and never answers (local listener) gives the No answer message naming host, port and TLS off, not 'os error'
- [x] test: Test connection and opening the connection show the same text for that server
- [x] test: a refused login still shows the server's error text

## Artifacts

- brief (= plan): `.kanban/briefs/Y-10.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-10-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 (WSL): Redis Test connection shows 'Resource temporarily unavailable (os error 11)'.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 13:34 kanban-flow: implement on sonnet
- 2026-11-13 13:43 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-13 overseer: session hit the 25-min timeout (escalation died at once); WIP committed on kanban/Y-10, back to 3-review-plan, rerun with KANBAN_TIMEOUT_MIN=60.
- 2026-11-13 16:25 kanban-flow: implement on sonnet
- 2026-11-13 16:29 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-13 overseer: worker start died (rc=1, kanban-run die path); work kept on kanban/Y-10, back to 3-review-plan.
- 2026-11-13 17:16 kanban-flow: implement on sonnet
- 2026-11-13 17:20 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-13 overseer: agent start timed out (Mac load 260 from leaked ce-devbox-hub test shells, now fixed); back to 3-review-plan.
- 2026-11-13 17:45 kanban-flow: implement on sonnet
- 2026-11-13 17:51 kanban-flow: STOPPED for the overseer: verify red after merge
- 2026-11-13 18:25 overseer: functional accept — functional accept: timeouts read 'No answer from <host>:<port> within <n> s' with the TLS hint for Redis; same mapping for SQL/ES; tests green. → 6-done
