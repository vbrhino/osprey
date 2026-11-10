---
id: N-17
title: Connection manager: folders, environments, profiles
type: build
complexity: hard
depends_on: [N-11, N-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with credentials for several clients and environments, I want a connection manager that groups my profiles by folder (e.g. `Acerta/DICCO`) and environment, colours each environment, and edits a profile with a password field and a read-only switch, so that I connect with one click and see at once how careful I must be.

## Scope

- `src/ui/profiles.rs`: `ProfileAction`, `ProfileManager`, `grouped`, `environment_color`, tests

## Out of scope

- storing (the app calls the store and the keychain)
- import/export
- test connection button (later)

## Acceptance criteria

- [x] `grouped` returns folders sorted, each with its profiles by environment then name; an empty folder name sorts first as `(no folder)`
- [x] list: per folder a collapsing header; per profile a row `name · env label` with a coloured env chip and a `RO` mark when read-only; double-click or `Connect` → `Connect(profile)`
- [x] `New` opens an empty form with `read_only` **on**, environment `Local`, port 1433, host empty, `trust_cert` and `encrypt` on
- [x] `Edit` opens the selected profile; the password field is empty and means `keep the stored password`; typing one → `Save { password: Some(..) }`, else `password: None`
- [x] `Save` validates with `crate::ui::connect::validate` plus a non-empty name; a failure shows in red and returns nothing
- [x] `Delete` asks a confirmation in the form (`Delete <name>?` Yes/No) before returning `Delete(id)`
- [x] `environment_color`: Production red, Acceptance orange, Test yellow, Dev green, Local grey; distinct from each other
- [x] `set_error` shows a message (e.g. a keychain or connect failure) under the list

## Artifacts

- brief (= plan): `.kanban/briefs/N-17.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-17-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 09:04 kanban-flow: implement on local
- 2026-11-10 09:30 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-10 10:09 overseer: functional accept — gating reviews accepted; build HEAD verify green (247 tests), live 22/22 → 6-done
