---
id: A-18
title: Binary-safe Redis
type: build
complexity: standard
depends_on: [A-09]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a Redis user with binary keys, I want the tree and commands to handle them, so that one odd key does not break browsing.

## Scope

- keys and arguments carried as bytes and shown escaped; `\xHH` arguments typeable; `#` comment lines skipped

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] live: a binary key does not fail the tree scan and shows escaped
- [x] `GET "\xff\xfe"` works
- [x] `# comment` + `PING` runs PING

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
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
