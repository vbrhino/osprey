---
id: Y-11
title: Password prompt: save the password in the chosen store
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user whose profiles have no stored password, I want to save a typed password from the prompt, so that each connection asks only once.

## Scope

- Save in <store> checkbox in the prompt
- write after a successful connect only
- locked vault unlocked once per session

## Out of scope

- store choice dialog
- vault format

## Acceptance criteria

- [x] kittest: vault store, profile without stored password: type password with Save checked, connect succeeds (live SQL), close and reopen the connection: no prompt; the vault holds the password
- [x] kittest: a failed connect with Save checked writes nothing to the store
- [x] kittest: with Save unchecked the password is kept for the session only (reopen: no prompt; new App with the same vault: prompt)
- [x] kittest: store 'This session only' shows no checkbox
- [x] kittest: opening three profiles in a row after one vault unlock never shows the unlock modal again

## Artifacts

- brief (= plan): `.kanban/briefs/Y-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-11-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 (WSL): a password is asked every time the connection is switched.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 13:43 kanban-flow: implement on sonnet
- 2026-11-13 overseer: flow crashed reading a missing review report after round 1 (rework code-guidelines, test-coverage); implementation committed on kanban/Y-11, back to 3-review-plan for a rerun.
- 2026-11-13 16:29 kanban-flow: implement on sonnet
- 2026-11-13 16:41 kanban-flow: STOPPED for the overseer: verify red after merge
- 2026-11-13 16:49 overseer: functional accept — functional accept: 'Save in <store>' checkbox (default on, hidden for session store), write only after a successful connect, locked vault unlocked once; red-after-merge was a timing flake (verify green on build: 1554 unit, password tests incl. live SQL 68 green). → 6-done
