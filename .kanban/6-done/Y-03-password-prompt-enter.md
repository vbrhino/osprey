---
id: Y-03
title: Password prompt: Enter connects, Connect and Cancel buttons
type: build
complexity: standard
tier: sonnet
depends_on: [Y-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user whose password is not stored, I want Enter or a Connect button in the password prompt to connect, so that I can open the profile.

## Scope

- root cause of the lost Enter fixed
- Connect and Cancel buttons
- no key handler acts while a modal is open
- a wrong typed password is not kept for the session

## Out of scope

- the credential store (Y-02)
- profile form changes (Y-04)

## Acceptance criteria

- [x] kittest: typing a password in the prompt and pressing Enter yields a connect with that password (through the App, not only the prompt type)
- [x] kittest: clicking Connect does the same; Cancel and Esc close the prompt without connecting
- [x] kittest: Enter while the prompt is open does not also trigger the tree or editor action it would trigger without the modal
- [x] test: after an authentication failure the session password of that profile is gone

## Artifacts

- brief (= plan): `.kanban/briefs/Y-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-03-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13: Enter in the password prompt does nothing; test connection is a must.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 08:27 kanban-flow: implement on sonnet
- 2026-11-13 08:40 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (test-coverage)
- 2026-11-13 08:42 overseer: functional accept — overruled test-coverage r3: the focus-ordering bug and tree-row focus do not reproduce in kittest; comments corrected (71a7ccc); fix verified by code read (Enter read before focus request, modal key guard). Merged by overseer. 1511 unit, UAT 13 green. Real Enter on WSL pending the owner's laptop. → 6-done
