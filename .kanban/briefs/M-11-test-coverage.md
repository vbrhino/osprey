# Review brief M-11 — facet: test-coverage

You review ONE facet of card M-11. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a small form for host, port, database, user and password, so that I can connect without writing a connection string.

## Scope

- `src/ui/connect.rs`: `validate`, `ConnectForm`, tests for `validate`

## Out of scope

- saving connections
- testing the connection from the form

## Acceptance criteria

- [ ] `validate` rejects an empty or whitespace-only host, port 0, and an empty user, each with its own message
- [ ] `validate` accepts an empty password
- [ ] `ConnectForm::new()` defaults: host `localhost`, port 1433, user `sa`, trust_cert and encrypt on
- [ ] the Connect button returns `Some(cfg)` only when `validate` passes, else shows the error in red (checked by the overseer)
- [ ] an empty database field gives `database: None`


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
