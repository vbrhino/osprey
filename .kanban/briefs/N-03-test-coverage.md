# Review brief N-03 — facet: test-coverage

You review ONE facet of card N-03. You do not fix anything; you do not commit.

## The card
## Story

As a user with client credentials, I want a connection to carry its read-only flag and never print its password, so that the gate knows what to enforce and no panic or log leaks a secret.

## Scope

- `src/conn/config.rs`: `read_only` field, hand-written `Debug`, `DbKey`, tests
- every struct literal of `ConnConfig` elsewhere gains `read_only: false` (compile fix only)

## Out of scope

- using `read_only` anywhere (N-08 does)
- `to_tiberius` and `display_name` behaviour

## Acceptance criteria

- [ ] `format!("{:?}", cfg)` never contains the password; a non-empty password prints as `"***"`, an empty one as `""`
- [ ] `Debug` still shows every other field, including `read_only`
- [ ] `DbKey` exists exactly as in `architecture.md`
- [ ] `to_tiberius` and `display_name` are unchanged (existing tests stay green)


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
