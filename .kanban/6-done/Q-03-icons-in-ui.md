---
id: Q-03
title: Replace symbol glyphs with icons
type: build
complexity: mechanical
depends_on: [Q-02]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want every icon to render, so that I see stars, pins and arrows instead of empty boxes.

## Scope

- string literals in `src/ui/**/*.rs` that use a symbol glyph

## Out of scope

- any layout or behaviour change
- text characters `…`, `—`, `·`, `→`, `×` in prose, accented letters, test data strings

## Acceptance criteria

- [x] no UI string in `src/ui` (outside tests and comments) contains `★ ☆ ▦ ▤ 📌 ⚠ ▶ ✓ ƒ ▾`; each became the matching `icons::` const (★ STAR, ☆ STAR, ▦ TABLE, ▤ LIST, 📌 PUSH_PIN, ⚠ WARNING, ▶ PLAY, ✓ CHECK, ƒ FUNCTION, ▾ CARET_DOWN)
- [x] the close mark of tabs uses `icons::X`, Export and Copy buttons show `icons::EXPORT` / `icons::COPY` before their label
- [x] existing tests that compared a glyph string compare against the icon const instead; the test count is unchanged

## Artifacts

- brief (= plan): `.kanban/briefs/Q-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-03-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 22:48 kanban-flow: implement on local
- 2026-11-10 23:25 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — no stray glyphs left in src/ui; icon consts in tabs/export/copy → 6-done
