# Review brief A-04 — facet: test-coverage

You review ONE facet of card A-04. You do not fix anything; you do not commit.

## The card
## Story

As a user of a protected profile, I want its rows never sent to a cloud AI provider, also after the connection closed, so that the local-only promise holds.

## Scope

- `ai_local_only` read from the stored profile of `tab.profile_id`; unknown profile → local-only (fail closed)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: local-only profile, run, disconnect → non-local providers are not listed and a request through one is refused
- [ ] test: a tab whose profile was deleted counts as local-only


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# A-04 review — test-coverage (r1)

`cargo test -q` passes. Both acceptance criteria have a test that fails against the old link-based rule (the link is closed in test 1; in test 2 the open link says "not local-only").

Findings:

- src/ui/app/tests/ai.rs:~205 (`a_tab_whose_profile_was_deleted_counts_as_local_only`) — empties `app.profiles` by hand, with the link still open. The real path is `app.delete(STORED_PROFILE)` (connection.rs:408), which also closes the link and reloads profiles; the test never runs it. A regression in how delete leaves the tab (for example it clears `tab.profile_id`, or reloads profiles in a way that changes the lookup) goes unseen. Low severity; use `app.delete` or add one assertion through it.
- src/ui/app/ai.rs:~111 — no test for a tab with `profile_id == None` (unsaved or new tab). It is the other fail-closed branch of `.and_then(..).is_none_or(..)`. A change to `is_some_and` or `unwrap_or(false)` would pass every current test. Low severity.
- src/ui/app/tests/ai.rs — no test that a closed connection of a profile *without* `ai_local_only` still lists and accepts cloud providers. A buggy "closed link ⇒ local-only" would pass all new tests (the card's "refuses nothing else" case only covers a connected link). Low severity.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
