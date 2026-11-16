# Review brief Y-25 — facet: test-coverage

You review ONE facet of card Y-25. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to choose app-wide how the object tree shows kinds — a grouped view with one row of kind chips, or a filtered view with chips per schema — so that the kind level no longer costs a row per kind per schema.

## Scope

- app setting `tree_view` = `grouped` | `filtered` in `app_settings`, default `grouped`
- context menu `View options` ▸ `Grouped view` / `Filtered view` (radio) on table, view, schema and database rows; the choice applies to every tree in the app and is saved
- grouped view (render A): chips `Tables n · Views n · Procs n · Fn n` under the filter box; a schema opens straight into one list of the lit kinds, kind glyph per row
- filtered view (render B): chips with counts on each schema row; an open schema lists the kinds lit on that row

## Out of scope

- the old kind branch rows as a third view
- saving per-schema chip state across restarts
- sticky path (Y-26), recents (Y-27)

## Acceptance criteria

- [ ] store test: `tree_view` round-trips; an unknown or missing value reads `grouped`
- [ ] kittest: right-click on a table → `View options` ▸ `Filtered view` saves `filtered`, and a second connection's tree also draws per-schema chips in the same frame series
- [ ] kittest grouped: chips default Tables + Views lit, with the database totals; an open schema `dbo` lists its tables then views (each kind by name), each row with its kind glyph; toggling `Procs` on adds the procedures; no `Tables`/`Views` header rows are drawn
- [ ] kittest filtered: each schema row carries chips only for kinds it holds, with counts; on open only Tables is lit; clicking the `Views` chip of `dbo` shows its views and not those of `hr`
- [ ] kittest: with a filter typed, both views show only hits; a kind chip with no hits is drawn weak
- [ ] procedures and functions keep their context menu (Script definition, Script as) and tables/views keep theirs (incl. New query, star)
- [ ] rows keep fixed heights: a long schema list scrolls and stays virtualised (Y-16 tests unedited)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
