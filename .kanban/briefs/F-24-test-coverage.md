# Review brief F-24 — facet: test-coverage

You review ONE facet of card F-24. You do not fix anything; you do not commit.

## The card
## Story

As a DBA, I want to end a runaway session from the activity view after a clear confirmation, so that I can unblock others.

## Scope

- Activity row → Kill: dialog with session, login, host, open transactions, statement; Confirm sends `KILL <id>` through the gate

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] refused on a read-only profile without the single-use override (tested)
- [ ] never offered for the app's own session
- [ ] a permission error is shown verbatim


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

# F-24 review — test-coverage (r3)

`cargo test -q`: all pass.

## r2 blocker
- Own session "never offered" — fixed. `kill_link` now fills `GridLink.skip` with rows where `is_me = 1`; `show_grid` leaves the entry out for them. `the_menu_of_the_apps_own_session_offers_no_kill` right-clicks the `54` cell, asserts the menu is open ("Copy as" present) and that `Kill session…` is absent. It fails if the entry is offered on the own row; the open-menu check keeps it from passing on a closed menu. The positive case on row 53 stays covered by the menu-click test.

## New defects from the fix
None found. `skip: Vec::new()` added to the existing `GridLink` literals.

Low-priority items from r1/r2 (`kill_link`/`target_of` edge cases, blocked/running early returns) unchanged and not blockers.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
