# Review brief S-06 — facet: test-coverage

You review ONE facet of card S-06. You do not fix anything; you do not commit.

## The card
## Story

As a developer on a client's SQL Server, I want disk, log and backup state at a glance, so that I can warn a DBA before the log fills up.

## Scope

- new `src/db/health.rs`; `Command::Health` in `src/db/protocol.rs`; handling in `src/db/worker.rs`; `tests/live.rs`

## Out of scope

- UI wiring (S-10)

## Acceptance criteria

- [ ] `Command::Health` runs the fixed queries of the architecture one by one on the open connection, outside the read-only gate, and sends `Event::Health`; a query refused for permissions becomes an item `n/a (needs VIEW SERVER STATE)` (or the permission the error names) and the others still report
- [ ] pure `assess(raw: &SqlHealthRaw) -> Health` applies the levels of the architecture (table tests: 15 % free → warn, 8 % → bad, log 96 % → bad, FULL with last log backup 30 h ago → warn, 2 blocked → warn); headline = the most severe item, else `disk <n> % free`
- [ ] live test on 14330: Health on `master` and on a user database returns items for uptime, disk, log, recovery model and blocked requests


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
