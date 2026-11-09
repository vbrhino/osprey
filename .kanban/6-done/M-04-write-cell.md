---
id: M-04
title: Format a SQL value into the cell arena
type: build
complexity: standard
depends_on: [M-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the DB thread, I want each SQL value formatted once, straight into the arena, the way SSMS shows it, so that the UI never formats and the hot path never allocates.

## Scope

- `src/model/cell.rs`: `write_cell` and tests

## Out of scope

- locale-specific formatting
- column type names (M-08)

## Acceptance criteria

- [x] NULL of any variant returns false and writes nothing
- [x] integers and floats print their `Display` form; `Bit` prints `1`/`0`
- [x] `Numeric` prints its exact decimal (`123.4500` at scale 4, `123` at scale 0, `-0.50`)
- [x] `Guid` prints uppercase hyphenated (`6F9619FF-8B86-D011-B42D-00C04FC964FF`)
- [x] `Binary` prints `0x` + uppercase hex, at most the first 1024 bytes, then `…` if longer
- [x] dates: datetime `2026-11-09 13:45:00.123`, datetime2(7) `2026-11-09 13:45:00.1234500` (exactly scale fraction digits, no dot at scale 0), smalldatetime `2026-11-09 13:45`, date `2026-11-09`, time `13:45:00.5`, datetimeoffset with `+01:00` offset
- [x] `write_cell` appends to `out` (existing content kept) using `std::fmt::Write`, no intermediate `String`

## Artifacts

- brief (= plan): `.kanban/briefs/M-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-04-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:12 kanban-flow: implement on local
- 2026-11-09 21:22 overseer: AC clarified after round 1 (fraction = column scale, Numeric scale 0). Round 2 brief was already sent; checked at functional review
- 2026-11-09 21:30 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (test-coverage)
- 2026-11-09 21:31 overseer: round 4 steered on local (one missing test: -123 at scale 0); merged by overseer, verify green
- 2026-11-09 21:31 overseer: functional accept — allocation-free formatting, scale digits per ruling; 4 local rounds → 6-done
