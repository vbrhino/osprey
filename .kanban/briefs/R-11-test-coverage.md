# Review brief R-11 — facet: test-coverage

You review ONE facet of card R-11. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want the app to ask what an engine can do, so that a third engine never falls into the SQL Server branches.

## Scope

- `src/ui/link.rs`, `src/ui/app/**`, `src/ui/app.rs`: every `is_kv()` / `tab_is_kv()` call

## Out of scope

- Backend verbs (R-12)
- new behaviour

## Acceptance criteria

- [ ] `grep -rn 'is_kv' src` is empty; `Link::kind()` and an app helper `tab_caps() -> Caps` (the active tab's link kind, Mssql caps when no link) exist
- [ ] each former branch asks the matching cap (explain, ai, completion, palette, databases, catalog, table_tabs) or, where it sends an engine-specific command, matches on `Backend` in `ui/link.rs`
- [ ] behaviour unchanged: all existing tests pass by name and count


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
