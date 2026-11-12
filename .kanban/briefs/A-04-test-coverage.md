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

# A-04 review — test-coverage (r2)

Re-review of the r1 findings against 751b675. `cargo test -q ai` passes.

- r1 #1 (deleted-profile test bypassed the real path): fixed. The test now calls `app.delete(STORED_PROFILE)`.
- r1 #2 (no test for a tab with `profile_id == None`): fixed. `only_the_profile_decides_what_a_closed_or_unbound_tab_may_ask` sets `profile_id = None` and asserts the cloud provider is not offered.
- r1 #3 (no test that a closed free profile keeps its cloud providers): fixed. The same test closes the link of a profile without the rule and asserts the cloud provider is still offered.

No new defects from the fix.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
