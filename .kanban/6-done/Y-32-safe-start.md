---
id: Y-32
title: Production profiles read-only by default; reconnect at start
type: build
complexity: standard
depends_on: [Y-31]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want new Production profiles read-only unless I say otherwise, and the connections I had open to come back when I start Osprey, so that I am safe by default and back at work at once.

## Scope

- profile form: choosing `Production` for a NEW profile ticks `Read only` (the user can untick it); an existing profile is never changed
- `Preferences` ▸ `Reconnect at start` (default on): at exit the ids of open connections are saved; at start those whose password is stored (or need none) reconnect, the rest stay closed without a prompt

## Out of scope

- forcing read-only on Production
- reconnecting profiles whose password is not stored

## Acceptance criteria

- [x] kittest: a new profile switched to `Production` shows `Read only` ticked; unticking it and saving keeps it off; editing an existing Production profile that is writable leaves it writable
- [x] app test: with two connections open at exit, a new App on the same store reconnects both (one connect each) when their passwords are in the vault; a profile without a stored password is not connected and no password prompt opens
- [x] app test: with `Reconnect at start` off, nothing connects at start
- [x] app test: a reconnect that fails at start shows its error under the profile like a manual connect, and is not retried (Windows/NTLM lockout rule)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-32.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-32-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "naast 'File' ook Preferences: 'Table -> View Options', 'Font -> Compact/Normal/Big', en nadenken over customization"; owner picked from the proposals: number format, date + NULL, editor settings, prod read-only by default, reconnect at start.
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 22:16 kanban-flow: implement on local
- 2026-11-16 23:03 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-16 23:20 overseer: functional accept — functional accept: new Production profiles default read-only (editable, existing ones untouched); reconnect at start from open_profiles with stored passwords only, one attempt, error under the profile, switch in Preferences; 1728 unit green. → 6-done
