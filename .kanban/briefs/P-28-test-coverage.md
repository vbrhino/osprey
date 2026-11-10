# Review brief P-28 — facet: test-coverage

You review ONE facet of card P-28. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want my AI provider commands saved, one of them the default, so that the AI panel knows what to run.

## Scope

- `src/store/ai.rs`: `AiProvider`, the three methods, tests

## Out of scope

- UI (P-29)

## Acceptance criteria

- [ ] `args` round-trip as a JSON array (spaces, quotes, unicode kept)
- [ ] saving one with `is_default: true` clears `is_default` on all others in the same transaction
- [ ] `ai_providers()` by name; delete removes one; a malformed `args` value loads as an error, not a panic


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
