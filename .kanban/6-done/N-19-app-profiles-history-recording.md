---
id: N-19
title: App: connect through profiles, environment bar, record history
type: build
complexity: hard
depends_on: [N-02, N-08, N-11, N-12, N-13, N-15, N-17]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to connect by picking a saved profile, see its environment and read-only state in a coloured bar, and have every query recorded for its database, so that the app is my daily connection manager.

## Scope

- `src/ui/app.rs`: store, profile manager, keychain, environment bar, history recording, tests
- `src/ui/connect.rs`: remove `ConnectForm` and its tests (keep `validate` and its tests)

## Out of scope

- explorer and history panel (N-20)

## Acceptance criteria

- [x] start: `Store::open_default()`; on failure an in-memory store and a red status `history and profiles are not saved: <error>`
- [x] not connected: the `Connections` window with the `ProfileManager` instead of the old form
- [x] `Connect(profile)`: the password from `secrets::password(id)` (`None` → empty), `Command::Connect` with the profile's `cfg` (including `read_only`); a keychain error shows via `set_error` and sends nothing
- [x] `Save`: `save_profile`, then `set_password(id, pw)` when `Some`, then the list reloads; `Delete`: `delete_profile` + `delete_password`, list reloads; errors via `set_error`
- [x] connected: a top bar filled with `environment_color` of the connected profile showing `folder / name · env`, a `READ ONLY` badge when read-only, the server line and `Disconnect`
- [x] every query started records `(session.context, sql)` with `record_query` before it is sent; no context yet → not recorded
- [x] connect failures still show in the manager (`set_error`)
- [x] the password never appears in any status text or log (the connected profile is kept with an empty password)

## Artifacts

- brief (= plan): `.kanban/briefs/N-19.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-19-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 09:30 kanban-flow: implement on local
- 2026-11-10 09:53 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 10:09 overseer: functional accept — gating reviews accepted; build HEAD verify green (247 tests), live 22/22 → 6-done
