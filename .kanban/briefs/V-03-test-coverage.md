# Review brief V-03 — facet: test-coverage

You review ONE facet of card V-03. You do not fix anything; you do not commit.

## The card
## Story

As a user about to load a whole table, I want to know how many rows that is before I say yes, so that I do not load 40 million rows by accident.

## Scope

- Load all on a single-SELECT run: `SELECT COUNT_BIG(*) FROM (<select without ORDER BY>) AS q` on a short-lived second connection with the same profile (through the read-only gate), then `About N rows (M more). Load all?`; otherwise `The total is unknown. Load all?`

## Out of scope

- counting Redis or ES

## Acceptance criteria

- [ ] pure fn `count_query(sql) -> Option<String>` (tested): one SELECT → wrapped count with ORDER BY dropped (also `TOP` kept, `ORDER BY` inside OVER() kept); two statements, EXEC, `SELECT … INTO`, a CTE → None
- [ ] live: Load all on a paused 50 000-row run asks `About 50 000 rows (49 000 more)`; Yes loads all; No keeps the pause
- [ ] the count runs on its own connection: the paused stream is untouched (live)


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
