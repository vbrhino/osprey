---
id: P-11
title: Export: CSV, TSV, JSON, Markdown, INSERT
type: build
complexity: standard
depends_on: [P-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to export or copy results as CSV, TSV, JSON, Markdown or INSERT statements, so that data goes into tickets, spreadsheets and scripts.

## Scope

- `src/model/export.rs`: `Format`, `export`, tests

## Out of scope

- dialogs and clipboard (P-12, P-14)

## Acceptance criteria

- [x] CSV: RFC 4180 — header row; a field with `,`, `"`, CR or LF is quoted and `"` doubled; NULL is an empty field; lines end in `\r\n`
- [x] TSV: header row; tab, CR, LF in a value become a space; NULL is empty; lines end in `\n`
- [x] JSON: an array of objects keyed by column name, NULL as `null`, all values as strings (cell text is already formatted); duplicate column names get `_2`, `_3`
- [x] Markdown: header, `---` row, `|` in values escaped as `\|`, newlines as `<br>`; NULL as `NULL`
- [x] INSERT: one `INSERT INTO <table> ([c1], [c2]) VALUES (N'…', NULL);` per row, `'` doubled, column names through `quote_ident`
- [x] `rows: Some(range)` writes only that range; the writer streams row by row (no whole-output `String`)

## Artifacts

- brief (= plan): `.kanban/briefs/P-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-11-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 10:32 kanban-flow: implement on local
- 2026-11-10 10:41 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — leaf module; ACs covered by its unit tests (431 green on build); visible behaviour re-checked with the app wiring cards → 6-done
