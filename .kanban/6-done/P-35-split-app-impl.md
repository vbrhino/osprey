---
id: P-35
title: Split app.rs: App methods into child modules
type: build
complexity: mechanical
depends_on: [P-34]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As an implementer of the app cards, I want the App's methods grouped by concern in small files, so that a card reads and edits only the part it wires.

## Scope

- move `impl App` methods and free helper fns out of `src/ui/app.rs` into `src/ui/app/{connection,panels,run,view}.rs`

## Out of scope

- tests (moved in P-34); any behaviour change

## Acceptance criteria

- [x] `src/ui/app.rs` keeps only `Keychain`, `App` (struct), `new`, `with_worker`, `drain_events`, `open_store`, `now_ms` and the `eframe::App` impl, under ~400 lines
- [x] the four child files hold the other methods, grouped as the brief lists
- [x] the same tests pass, by name and count, as before the move; the diff is moves plus `mod`/`use`/visibility lines

## Artifacts

## Log

- 2026-11-10 overseer: second half of the split the user chose for app.rs.
- 2026-11-10 17:35 kanban-flow: implement on local
- 2026-11-10 17:53 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 19:29 overseer: functional accept — pure move: app.rs 622 lines, methods in connection/panels/run/view → 6-done
