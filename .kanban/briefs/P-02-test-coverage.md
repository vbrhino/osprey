# Review brief P-02 — facet: test-coverage

You review ONE facet of card P-02. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a confirm-before-write setting per database, and the store ready for tabs, AI providers and the AI-local-only flag, so that the following cards only add queries.

## Scope

- `src/store/db.rs`: migration 2
- `src/store/settings.rs`: `confirm_writes`, `set_confirm_writes`, tests

## Out of scope

- using the setting (P-10)
- tabs, providers, profile flag queries (P-22, P-28, P-03)

## Acceptance criteria

- [ ] migration 2 adds `db_settings`, `ai_providers`, `tabs` and `profiles.ai_local_only INTEGER NOT NULL DEFAULT 0` as in `architecture.md`, and sets `user_version = 2`
- [ ] a version-1 store file with a profile opens, migrates to 2 and keeps the profile
- [ ] `confirm_writes` of a key never set is `None`; after `set_confirm_writes(key, true)` it is `Some(true)`, after `false` `Some(false)`
- [ ] settings of two databases on one server, and of one database name on two servers, are independent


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
