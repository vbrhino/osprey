# Review brief S-09 — facet: test-coverage

You review ONE facet of card S-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the health pill to stay current for the connection I look at, so that it is useful without asking.

## Scope

- `src/ui/link.rs`: `Backend::health()`, `Link.health: Option<Health>`
- `src/ui/app/**`: poll and show
- `src/ui/settings.rs`: `Server health` on/off (default on)
- a UAT screenshot step

## Out of scope

- history of figures

## Acceptance criteria

- [ ] on `Connected` and then every 60 s each open link is asked for health (not while a health request of that link is pending); `Event::Health` stores it on the link; `HealthFailed` keeps the last figures and marks the pill unknown (tested with fake handles and a fake clock or `ctx.input(|i| i.time)`)
- [ ] the connection bar shows `show_health` for the active tab's link at its right end; switching tabs switches the figures (tested)
- [ ] the setting off stops polling and hides the pill (tested)
- [ ] UAT scenarios that connect take a screenshot with the pill visible; one scenario opens the popup on SQL Server and asserts an item `Log` exists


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
