# Review brief P-25 — facet: test-coverage

You review ONE facet of card P-25. You do not fix anything; you do not commit.

## The card
## Story

As the AI integration, I want one function that turns the app state into a bounded, privacy-aware context, so that every provider and task understands the same inputs and never sees data it was not given.

## Scope

- `src/ai/context.rs`: `AiContext`, `ResultSummary`, `ContextInput`, `build`, `render`, tests

## Out of scope

- prompts (P-26)
- sending (P-27)

## Acceptance criteria

- [ ] `tables` = catalog objects named in the SQL (via `identifier_at`-style matching on tokens: `[s].[t]`, `s.t`, bare `t` matching any schema, dbo first), each with columns and types, at most 30 objects
- [ ] `result` is `None` when `include_rows` is false, whatever `result` holds; else columns + `row_count` + at most 50 rows, each cell cut at 200 chars with `…`
- [ ] no password, host or user name ever appears (the input has none; a test builds a context and asserts the rendered text holds only what the input gave)
- [ ] `render` is deterministic: sections `## Database` (server, database, environment, read-only), `## Schema` (tables as `CREATE TABLE`-like lines), `## SQL` (fenced), `## Selection`, `## Last error`, `## Result`; empty sections omitted; schema first so it can be cached
- [ ] result rows render as a Markdown table


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
