---
id: Y-12
title: Export and import connection profiles (passwords optional, encrypted)
type: build
complexity: hard
depends_on: [Y-11]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user with several PCs, I want to export my connection profiles and import them elsewhere, so that I set them up once.

## Scope

- export selected profiles to a file
- optional passwords sealed with an export password
- import with preview and per-profile skip/replace/keep both
- passwords into this PC's chosen store

## Out of scope

- sync or cloud
- settings, history, favorites, AI keys

## Acceptance criteria

- [ ] test: export then import into an empty store yields equal profiles (all fields but id)
- [ ] test: the file without passwords contains no password; with passwords no password appears in plain text and a wrong export password opens nothing
- [ ] test: a tampered sealed block is rejected and changes nothing
- [ ] test: import with 'skip' leaves an existing profile untouched, 'replace' overwrites it, 'keep both' adds '<name> (2)'
- [ ] test: a read-only profile imports read-only
- [ ] kittest: export dialog with Include passwords asks the export password twice and refuses a mismatch
- [ ] kittest: importing a file with passwords into a vault store writes them to the vault; connecting needs no prompt (live SQL)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-12-*.md`

## Log

- 2026-11-13 `1-requirement` — owner request 2026-11-13: share/move connection profiles between PCs, passwords re-entered or unlocked.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 17:20 kanban-flow: implement on opus
- 2026-11-13 17:24 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-13 overseer: agent start timed out (Mac load 260 from leaked ce-devbox-hub test shells, now fixed); back to 3-review-plan.
- 2026-11-13 17:51 kanban-flow: implement on opus
- 2026-11-13 18:12 kanban-flow: STOPPED for the overseer: verify red after merge
