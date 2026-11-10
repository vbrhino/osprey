# Review brief N-18 — facet: test-coverage

You review ONE facet of card N-18. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a panel listing my earlier queries on this database, newest first with favorites on top, searchable, so that I can load, re-run or star a query in one click.

## Scope

- `src/ui/history.rs`: `HistoryAction`, `HistoryPanel`, `preview`, `relative_time`, tests

## Out of scope

- loading entries (the app calls the store on context or filter change)

## Acceptance criteria

- [ ] `preview` collapses whitespace runs (newlines included) to one space, trims, and cuts at `max_chars` characters (not bytes) with `…`
- [ ] `relative_time`: < 1 min `just now`, < 1 h `N min ago`, < 24 h `N h ago`, < 7 d `N d ago`, else `YYYY-MM-DD` (UTC); a future time reads `just now`
- [ ] a filter box on top; editing it returns `FilterChanged` (the app reloads with `filter()`)
- [ ] each row: `★`/`☆` toggle (→ `SetFavorite`), the preview (hover: full SQL), run count and relative time; click → `Load(sql)`, double-click → `Run(sql)`, context menu `Delete` → `Delete(id)`
- [ ] an empty list says `No queries yet on this database`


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
