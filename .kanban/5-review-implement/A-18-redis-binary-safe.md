---
id: A-18
title: Binary-safe Redis
type: build
complexity: standard
depends_on: [A-09]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a Redis user with binary keys, I want the tree and commands to handle them, so that one odd key does not break browsing.

## Scope

- keys and arguments carried as bytes and shown escaped; `\xHH` arguments typeable; `#` comment lines skipped

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: a binary key does not fail the tree scan and shows escaped
- [ ] `GET "\xff\xfe"` works
- [ ] `# comment` + `PING` runs PING

## Artifacts

- brief (= plan): `.kanban/briefs/A-18.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-18-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:22 kanban-flow: implement on sonnet
- 2026-11-12 10:28 kanban-flow: STOPPED for the overseer: verify red after merge
