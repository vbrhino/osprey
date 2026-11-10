---
id: N-02
title: Editor: Ctrl+Enter, a Run button, set_text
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

As a user whose Cmd+Enter belongs to Karabiner, I want Ctrl+Enter and a Run button to run my SQL, and other panes to be able to load SQL into the editor, so that running a query never depends on a single shortcut.

## Scope

- `src/ui/editor.rs`: shortcut, Run button, `set_text`, hint text, tests

## Out of scope

- Cmd+Enter (must no longer run)
- syntax highlighting
- any other file

## Acceptance criteria

- [x] Ctrl+Enter (the physical Control key, also on macOS) returns `Some(sql_to_run(..))`; Cmd+Enter does not
- [x] a `Run` button above the editor returns the same `Some(sql)` when clicked
- [x] a blank buffer runs nothing (both ways)
- [x] `set_text` replaces the buffer and clears the remembered selection, so the next run sends the whole new text
- [x] an empty editor shows the hint `SQL — Ctrl+Enter or Run`

## Artifacts

- brief (= plan): `.kanban/briefs/N-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-02-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 07:56 kanban-flow: implement on local
- 2026-11-10 08:08 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
