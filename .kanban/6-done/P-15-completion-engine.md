---
id: P-15
title: Completion engine from the catalog
type: build
complexity: hard
depends_on: [P-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user typing SQL, I want table, column and keyword suggestions from the real catalog, so that I write correct names without looking them up.

## Scope

- `src/ui/complete.rs`: `Candidate`, `complete`, `identifier_at`, tests

## Out of scope

- the popup (P-16)

## Acceptance criteria

- [x] after `FROM`, `JOIN`, `UPDATE`, `INTO` (also after `,` in a FROM list): tables and views, `schema.name` inserted as `[schema].[name]` unless the schema is `dbo` (then `[name]`)
- [x] after `x.` where `x` is an alias (`FROM t x`, `FROM t AS x`) or a table name in the statement: the columns of that table, in column order
- [x] elsewhere: columns of the tables in the statement's FROM/JOIN, then tables, then T-SQL keywords
- [x] the word before the cursor filters: case-insensitive prefix matches first, then substring; the returned range is that word, so accepting replaces it
- [x] inside a string or comment: no candidates
- [x] `identifier_at` returns `(Some("s"), "t")` for `[s].[t]` and `s.t`, `(None, "t")` for `t`, with the cursor anywhere in it
- [x] 1 000 objects × 20 columns: `complete` runs in < 2 ms (release; test with a timing assert behind `#[ignore]`)

## Artifacts

- brief (= plan): `.kanban/briefs/P-15.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-15-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 11:11 kanban-flow: implement on local
- 2026-11-10 11:59 kanban-flow: STOPPED for the overseer: rework round 2 ended without a report
- 2026-11-10 12:00 overseer: back to 4-implement; open findings appended to the brief (flow restarted on the new review matrix)
- 2026-11-10 12:07 kanban-flow: implement on local
- 2026-11-10 12:34 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-10 14:48 overseer: back to 4-implement; timed-out partial rewrite (deleted the tests) discarded, saved outside the repo; code-guidelines r1 nits overruled (style/alloc, perf test is the bar)
- 2026-11-10 14:48 kanban-flow: implement on local
- 2026-11-10 15:24 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 15:59 overseer: functional accept — 17 tests incl. FROM-list comma, [bracket word, comma outside FROM; code-guidelines nits overruled (perf test is the bar) → 6-done
