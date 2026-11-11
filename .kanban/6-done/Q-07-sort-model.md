---
id: Q-07
title: Sort model: value kinds and a sorted row order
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

As a user, I want results sorted by what the values are, so that 10 comes after 9 and dates sort by time.

## Scope

- new `src/model/sort.rs`, `src/model/mod.rs` declaration

## Out of scope

- the grid header (Q-09)
- running it off the UI thread (Q-25)

## Acceptance criteria

- [x] `value_kind`: `int`, `bigint`, `smallint`, `tinyint`, `decimal(10,2)`, `numeric`, `float`, `real`, `money`, `smallmoney` → Number; `char(10)`, `varchar(max)`, `nvarchar`, `nchar`, `text`, `ntext`, `xml`, `sysname` → Text; `date`, `datetime`, `datetime2(7)`, `smalldatetime`, `time`, `datetimeoffset` → Date; `bit` → Bit; `uniqueidentifier`, `varbinary` → Other; case-insensitive
- [x] Number sorts numerically (`9` before `10`, `-2` before `1`, `1.5` between); a cell that does not parse sorts after every number
- [x] Text compares ignoring case (`apple` before `Banana`); Date, Bit and Other compare the text
- [x] NULL first ascending, last descending; equal values keep their original order (stable) in both directions
- [x] 1 000 000 rows of one Number column sort in under 1 s in a release-mode check (`#[ignore]` test or the bench example, reported in the card)

## Artifacts

- brief (= plan): `.kanban/briefs/Q-07.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-07-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 22:40 kanban-flow: implement on local
- 2026-11-10 23:18 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — kinds, numeric/case/NULL/stable order and 1M-row timing covered → 6-done
