# Review brief A-09 — facet: test-coverage

You review ONE facet of card A-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want secrets masked and my history bounded, so that the tool never shows or keeps more than it must.

## Scope

- Redis `CONFIG GET` masks values of `requirepass`, `masterauth`, `*password*` as `***`
- per AI provider: include server name and last error text yes/no (default no for non-local)
- history retention setting (days, default 90) pruning on start

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `CONFIG GET requirepass` on a read-only profile shows `***`
- [ ] test: a non-local provider prompt carries no server name or error text by default
- [ ] test: entries older than the retention are pruned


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
