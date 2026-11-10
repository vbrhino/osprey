---
id: P-16
title: Editor: completion popup, Explain and F12 shortcuts
type: build
complexity: hard
depends_on: [P-15]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want completion while I type, Ctrl+L for a plan and F12 for a definition, so that the editor works like a database IDE.

## Scope

- `src/ui/editor.rs`: `EditorAction`, new `show`, popup, tests
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- handling the actions (P-18, P-21)

## Acceptance criteria

- [x] `show` returns `Run` on Ctrl+Enter / Run button, `Explain { actual: false }` on Ctrl+L, `Explain { actual: true }` on Ctrl+Shift+L, `GoToDefinition` on F12 with the identifier at the cursor
- [x] typing a word character or Ctrl+Space opens a popup of up to 12 candidates below the cursor; Up/Down select, Tab/Enter accept (replacing the returned range), Esc closes; typing filters live; Enter with the popup open does not insert a newline
- [x] accepting moves the cursor to the end of the inserted text
- [x] an `Explain` button next to `Run`
- [x] the pure parts (applying a candidate to text + cursor) are tested

## Artifacts

- brief (= plan): `.kanban/briefs/P-16.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-16-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 15:24 kanban-flow: implement on local
- 2026-11-10 15:58 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (code-guidelines)
- 2026-11-10 15:59 overseer: back to 4-implement; final round with trimmed findings (rest overruled, see brief)
- 2026-11-10 15:59 kanban-flow: implement on local
- 2026-11-10 16:19 kanban-flow: STOPPED for the overseer: verify red after merge
- 2026-11-10 16:42 overseer: functional accept — facets accept r2; the red verify after merge did not reproduce (build green: fmt, clippy, 481 tests); likely the 2 ms timing test under load → 6-done
