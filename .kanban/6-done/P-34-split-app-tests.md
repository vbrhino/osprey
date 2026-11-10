---
id: P-34
title: Split app.rs: tests into src/ui/app/tests/
type: build
complexity: mechanical
depends_on: [P-10]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As an implementer of the app cards, I want `src/ui/app.rs` small enough to read in one go, so that a card that wires the app stays within its time box.

## Scope

- move `mod tests` (~2,400 of the 3,300 lines) out of `src/ui/app.rs` into `src/ui/app/tests/`, split by topic; `app.rs` keeps `#[cfg(test)] mod tests;`

## Out of scope

- the non-test code of `app.rs` (P-35); any change to a test

## Acceptance criteria

- [x] `src/ui/app.rs` holds no test code; `src/ui/app/tests/mod.rs` holds the shared imports, constants, statics and helpers; topic files hold the tests
- [x] the same tests pass, by name and count, as before the move
- [x] no test body, helper or doc line changed (the diff is moves plus `mod`/`use`/visibility lines)

## Artifacts

## Log

- 2026-11-10 overseer: P-14 timed out three times on the local model on the 3,300-line app.rs; the user chose a split first, fully local.
- 2026-11-10 17:25 kanban-flow: implement on local
- 2026-11-10 17:35 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 19:29 overseer: functional accept — pure move: tests by topic in app/tests, count unchanged → 6-done
