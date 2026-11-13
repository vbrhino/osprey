# Review brief Y-14 — facet: test-coverage

You review ONE facet of card Y-14. You do not fix anything; you do not commit.

## The card
## Story

As the maintainer, I want the transfer tests to be independent, so that a parallel test run is reliable.

## Scope

- closure-based dialog seam per App
- statics removed from the transfer tests

## Out of scope

- any user-visible change

## Acceptance criteria

- [ ] `cargo test --lib -- --include-ignored tests::transfer` with live SQL env passes 5 times in a row in parallel (default threads)
- [ ] no `static` path slot remains in src/ui/app/tests/transfer.rs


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
