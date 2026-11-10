# Review brief P-23 — facet: test-coverage

You review ONE facet of card P-23. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want several editor tabs, each keeping its own results, and to pin a result set so the next run does not replace it, so that I compare and switch without re-running.

## Scope

- `src/ui/tabs.rs`: `Tab`, `Tabs`, tests

## Out of scope

- wiring (P-24)

## Acceptance criteria

- [ ] `new(saved)` restores titles and SQL, at least one tab (`Query 1`)
- [ ] `add` appends `Query N` (lowest free N) and selects it; `close` of the last tab leaves one empty tab; closing the running tab keeps `running` pointing at nothing (its results are dropped)
- [ ] `start(query_id)` marks the active tab running and clears its sets and plans (not its pinned sets); `running(id)` returns that tab only for the current id; `finish` clears `running`
- [ ] `pin(i)` copies set `i` of the active tab into `pinned` titled `Result i — HH:MM`; pinned sets survive later runs
- [ ] `saved()` returns title + editor text per tab in order
- [ ] the tab strip: click selects, `×` closes, `+` adds, double-click renames inline; the running tab shows a spinner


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
