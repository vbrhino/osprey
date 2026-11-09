# Review brief M-15 — facet: test-coverage

You review ONE facet of card M-15. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want the live tests to reach only the server I name, so that they never send logins to whatever happens to listen on localhost:1433 (on this Mac: a tunnel to a client database).

## Scope

- `tests/live.rs`: host and port from `MSSQL_TEST_HOST` / `MSSQL_TEST_PORT`, both required alongside `MSSQL_TEST_PASSWORD`; a test without them fails with a message naming the three variables
- the file's `//!` doc names the three variables

## Out of scope

- any change under `src/`

## Acceptance criteria

- [ ] `tests/live.rs` contains no literal port or host
- [ ] `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored` is green (checked by the overseer)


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
