# Review brief T-07 — facet: test-coverage

You review ONE facet of card T-07. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want one thread handle and one uplink for all engines, so that a new engine reuses them.

## Scope

- `pub struct Handle<C> { commands, events, cancel }`; `WorkerHandle`, `KvHandle`, `EsHandle` become aliases; one `Uplink` in `engine`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] one `struct Uplink` and one handle struct in the crate
- [ ] no test edits beyond imports
- [ ] the three live suites stay green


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
