# Review brief Y-44 — facet: test-coverage

You review ONE facet of card Y-44. You do not fix anything; you do not commit.

## The card
## Story

As a user browsing an index, I want nested fields summarised and the meta columns hidden when they say nothing, so that the grid shows the document fields.

## Scope

- an array of objects shows as `2 lines` (the field's last path segment, singular/plural by count) in weak text; an object as `{3 fields}`; arrays of scalars as `a, b, c` cut at 60 chars
- `_index` shown only when the hits come from more than one index; `_score` only when the query has a scoring clause (search box text or a `match`); `_id` stays, weak, at the far right
- dates of a `date` field shown as `YYYY-MM-DD HH:MM` (UTC suffix `Z` dropped, tooltip the raw value)

## Out of scope

- the document pane (Y-45)

## Acceptance criteria

- [ ] live: `shop-orders-2026` match_all shows no `_index`/`_score`, `lines` as `2 lines` style text, `_id` last
- [ ] live: searching `paid` shows `_score`; searching `shop-orders*` (an alias over one index) still hides `_index`
- [ ] test: export and copy keep the raw JSON of `lines` (display only)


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

# Y-44 review r2 — test-coverage

`cargo test -q`: green (1962 unit + integration; live tests ignored). I did not run fmt or clippy.

## r1 findings

| # | state |
|---|---|
| 1 export | fixed: `Format::Json` export asserted to carry `A-1` and not `2 lines` |
| 2 SCORING_CLAUSES | fixed: loop over all 10 clauses, nested `bool.must`/`should`, `function_score`, `None` body, bad JSON |
| 3 filter context | fixed and pinned: `filter`/`must_not`/aggs and a field named `match` give no `_score`. Console test added in `index_query.rs` |
| 4 array summary | fixed: table covers dotted path, singular and plural, `status`, `city`/`cities`, `box`, mixed and nested arrays |
| 5 `{1 field}`, `{0 fields}`, `[abc` | fixed |
| 6 date tooltip and shape | fixed: hover asserted for date; fraction, offset, `date_nanos` and near-misses incl. non-ASCII. For `lines`, `hovered` asserts the raw JSON on hover |
| 7 keyword column stays raw | fixed |
| 8 weak `_id` | partly fixed: app-level test asserts `2 lines` and the `_id`/row number are weak. The "no `_id` column → None" and key-tab arms of `weak_column` are still untested |
| 9 non-index tab wiring | NOT fixed |
| 10 scalar list | fixed: short list, non-string items, 20/21 items, multi-byte cut |
| 11 `spans_indexes` | fixed: no `_index`, and one hit missing it |
| 12 column order | fixed: combined `match`/`_index`/`_score`/fields/`_id` test |
| 13 UAT positive control | fixed: `sees_exactly("_id")` at es.rs:66 |
| 14 live `lines` | accepted as-is (covered at app level and in the UAT) |
| weak test `columns().len()==1` | fixed: asserts the name |

## Still open

1. src/ui/app/tests/index_tabs.rs — no test that a non-index tab (SQL/Redis result with a JSON `varchar`) stays raw through `show_results`. `documents` is wired in two places in view.rs (`column_widths` call and `GridView`), both from `tab.index().is_some()`. If either is always true, a SQL result holding `[{"a":1}]` shows `1 a`, and no test fails. Only the grid-level `documents: false` test exists. Add one app test: SQL tab with a JSON cell draws the raw text, and the `_id`-named column on a SQL tab is not weak (covers `weak_column`'s `_ => None` arm).

No new defects from the fixes.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
