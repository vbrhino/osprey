# Review brief Q-04 — facet: test-coverage

You review ONE facet of card Q-04. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want profiles to carry a kind and a colour and tabs to remember their connection, so that Redis profiles, coloured pills and bound tabs survive a restart.

## Scope

- `src/store/db.rs`: migration 3
- `src/store/profiles.rs`: `Kind`, `Profile.kind`, `Profile.color`
- `src/store/tabs.rs`: `SavedTab.profile_id`
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- UI for kind and colour (Q-05)
- using `profile_id` (Q-14)

## Acceptance criteria

- [ ] migration 3 adds `profiles.kind TEXT NOT NULL DEFAULT 'mssql'`, `profiles.color TEXT`, `tabs.profile_id INTEGER` and sets `user_version = 3`
- [ ] a version-2 store with a profile and a saved tab opens, migrates to 3, keeps both; the profile reads back `Kind::Mssql`, `color: None`; the tab `profile_id: None`
- [ ] `save_profile` / `profiles` round-trip `kind` and `color` (`#rrggbb` lower-case in the column); an unreadable colour text reads back as `None`; an unknown kind text makes `profiles()` return a `StoreError`
- [ ] `save_tabs` / `tabs` round-trip `profile_id`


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
