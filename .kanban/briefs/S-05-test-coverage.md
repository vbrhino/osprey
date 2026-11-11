# Review brief S-05 — facet: test-coverage

You review ONE facet of card S-05. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a small health indicator in the connection bar, so that I notice a full disk or log before it bites.

## Scope

- new `src/engine/health.rs`
- `src/db/protocol.rs`: `Event::Health`, `Event::HealthFailed`; one ignore arm in `src/ui/app.rs`
- new `src/ui/health_widget.rs`

## Out of scope

- engine queries (S-07..S-09)
- polling (S-10)

## Acceptance criteria

- [ ] `Health::worst` orders Bad > Warn > Unknown > Ok; `bytes` formats 0 B, 1023 B, 1,0 KB, 1,5 GB (comma decimal, tested)
- [ ] `show_health(ui, None)` draws a grey `?` pill named `Server health unknown`; with a health it draws a pill in the worst level's colour with the headline, named `Server health <level>: <headline>`; a click opens a popup listing every item (label, value, level dot) (kittest test)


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
