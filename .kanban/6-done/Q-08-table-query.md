---
id: Q-08
title: Table query: filters and order into a SELECT
type: build
complexity: standard
depends_on: [Q-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want filters and a sort on a table turned into safe SQL, so that I can browse a table without typing WHERE clauses.

## Scope

- new `src/sql/table_query.rs`, `src/sql/mod.rs` declaration

## Out of scope

- the filter bar UI (Q-11)
- the app wiring (Q-24)

## Acceptance criteria

- [x] `TableQuery::new("shop","sales","orders").sql()` is `SELECT TOP (1000) * FROM [shop].[sales].[orders];`
- [x] filters join with ` AND ` after one `WHERE`; order adds ` ORDER BY [c]` or ` ORDER BY [c] DESC`; filters with an empty value are left out; all filters empty → no WHERE
- [x] Text Like `ab'c` → `[name] LIKE N'%ab''c%'`; Equals on Text → `[name] = N'ab''c'`; Number `42` → `[qty] = 42`, `-1.5` accepted, `1; DROP` refused with an error naming the column; Date `2026-01-01` → `[d] >= '2026-01-01'` (quote doubled too); Bit accepts only `0`/`1`; Other → `= N'…'`
- [x] IsNull / IsNotNull ignore the value: `[c] IS NULL`; NotEquals `<>`, AtMost `<=`
- [x] `Filter::new` picks Like for Text, Equals for Number/Bit/Other (Bit with value `1`), AtLeast for Date; `on_value(.., None, false)` is IsNull, `(.., None, true)` IsNotNull, `(.., Some(v), false)` Equals v, `(.., Some(v), true)` NotEquals v
- [x] identifiers with `]` are escaped through `catalog::quote_ident`
- [x] `cycle_order`: same column asc → desc → None; another column → asc

## Artifacts

- brief (= plan): `.kanban/briefs/Q-08.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-08-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 23:18 kanban-flow: implement on local
- 2026-11-10 23:31 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — literals escaped, numbers validated char by char (no comment/extra-token path), quote_ident for names → 6-done
