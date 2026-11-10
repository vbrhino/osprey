# P-25 review — test-coverage, round 2

Scope: rework commit `ed082b4` against round-1 findings. `cargo fmt --check`, `clippy -D warnings` clean; 19 context tests pass.

## Round-1 findings

| # | Finding | Status |
|---|---------|--------|
| 1 | case-insensitive matching | partly fixed, see below |
| 2 | `(n of m rows)` note | fixed: `\n(50 of 60 rows)\n` asserted, a 50-row result asserts no note |
| 3 | headings-only order test, twice-render trivia | fixed: `render_of_a_whole_session` exact golden |
| 4 | `schema_line` kinds, no columns, empty detail | fixed: `every_kind_of_object_is_described` |
| 5 | `ConnConfig` theatre in the privacy test | fixed: removed, comment states the type is the guard |
| 6 | blank selection, error and SQL | fixed: `render_omits_empty_sections` covers all three |
| 7 | 200/201 cell boundary | fixed: `a_cell_is_cut_after_two_hundred_characters` |
| minor | `]]`, `""` unquoting, `\r\n`, `\r` | fixed |

New behaviour in the fix: `render` now emits `## Database` when only `read_only` is set (`:288`). Tested both ways (`- read-only: yes` alone; `read_only: false` + blank input → `""`). No defect.

## Findings

- `src/ai/context.rs:440` (test `names_match_whatever_case_they_are_written_in`, `:682-701`): the schema filter's case-insensitivity is still not pinned, and round 1 named it explicitly. The only qualified reference written in another case is `Sales.Orders`. The bare `Orders` in the same SQL already brings in `SALES.Orders`. Swap `object.schema.eq_ignore_ascii_case(&schema.text)` for `object.schema == schema.text` and `Sales.Orders` matches nothing, yet the expected list is unchanged, so the test stays green. No other test qualifies a name in a case different from the catalog's.
  - Effect: `FROM Sales.Orders` against catalog schema `sales` would silently drop the table.
  - Fix: one qualified-only case, e.g. `SELECT * FROM Sales.Orders` against `[object("SALES", "Orders"), object("dbo", "Orders")]`, asserting exactly `[SALES.Orders]`.
  - The dedup comparison (`:352`) compares catalog objects with each other, not with SQL text, so SQL casing cannot reach it. I withdraw that part of the round-1 finding.

VERDICT: rework
KANBAN-DONE P-25
