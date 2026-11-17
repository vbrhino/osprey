---
id: Y-40
title: One value view: JSON tree, dates from epoch, hex, text
type: build
complexity: hard
tier: sonnet
depends_on: [Y-39]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user reading a stored value (a Redis field, an ES field, a Pulsar payload), I want it shown in the shape it has, so that I read JSON as a tree, an epoch as a date and binary as hex.

## Scope

- `ui::value_view`: takes bytes or text and draws: JSON (object/array that parses) as a collapsible tree with coloured keys/strings/numbers; a whole number between 1e12 and 4e12 (or 1e9..4e9) with its local date-time weak beside it; non-UTF-8 as a hex dump (offset, 16 bytes, ASCII); else wrapped text
- a size cap: above 1 MiB only the first MiB is parsed/drawn, with a note
- a value pane: right of the grid in Redis key tabs, shows the selected cell through `value_view`, with its kind and size and `Copy`; the pane is foldable and its width is stored in `app_settings`
- the grid shows a detected JSON cell as compact one-line JSON and an epoch cell with its date as weak suffix (RX2)
- formatting runs once per selected cell, never per frame (cache by cell id)

## Out of scope

- ES and Pulsar use it in their own cards (Y-45, Y-35)
- editing values

## Acceptance criteria

- [x] test: `{"user":7,"since":1763290000000}` classifies as JSON; `since` gets a date suffix; `7` does not
- [x] test: bytes `00 ff 10` classify as binary and render a hex line `00000000  00 ff 10` with `...` in the ASCII column
- [x] test: a 3 MiB JSON string parses only its first MiB and says so
- [x] kittest: selecting the `city` cell of `shop:customer:1` shows `Antwerpen` in the pane with `text · 9 B`
- [x] perf: drawing a selected 1 MiB JSON value costs no parse per frame (a counter in the test shows one parse over 10 frames)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-40.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-40-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 01:51 kanban-flow: implement on local
- 2026-11-17 03:53 kanban-flow: STOPPED for the overseer: rework round 3 ended without a report
- 2026-11-17 overseer: STOPPED after round 3 (the local worker stalled on a permission prompt while the local arbiter answered http 400; round-2 findings unfixed, incl. per-frame JSON/date parsing of visible cells). Owner: rework on Sonnet (`tier: sonnet`). Brief got a round-4 section listing the findings.
- 2026-11-17 07:50 kanban-flow: implement on sonnet
- 2026-11-17 07:58 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-17 08:01 overseer: functional accept — functional accept (round 4 on Sonnet): value_view (JSON tree capped 1 000 fields/items, epoch dates, hex, text, 1 MiB cut), value pane on key tabs, grid forms built once per cell behind a cheap needs_form check (plain cells borrow as before), cache check compares ends not the whole value; 1867 unit green. Follow-up for Y-48: grid Forms cache is per (row, col) and only cleared on format change or clear(), so scrolling a 1M-row set with a non-default format keeps a form for every cell seen. → 6-done
