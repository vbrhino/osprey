---
id: Y-17
title: TLS checkbox labelled and defaulted per kind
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

As a user adding a Redis or ES connection, I want a clearly labelled TLS option with a sensible default, so that a plain server connects.

## Scope

- labels per kind
- defaults per kind for new profiles
- trust-cert only with TLS

## Out of scope

- TLS negotiation

## Acceptance criteria

- [x] kittest: a new Redis profile shows `TLS` unchecked and no trust-cert box
- [x] kittest: a new ES profile with host `https://x.example.test` has TLS checked, with `http://` unchecked
- [x] kittest: a new SQL profile shows `Encrypt connection (TLS)` checked
- [x] kittest: editing a saved Redis profile with encrypt=true keeps it checked

## Artifacts

- brief (= plan): `.kanban/briefs/Y-17.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-17-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 (WSL): left panel list cut at a fixed height; TLS checkbox for Redis not findable.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 19:00 kanban-flow: implement on sonnet
- 2026-11-13 19:08 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-13 19:09 overseer: functional accept — functional accept: 'TLS' (Redis/ES) / 'Encrypt connection (TLS)' (SQL), defaults per kind and https scheme, trust-cert only with TLS; kittests green. → 6-done
