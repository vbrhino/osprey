# Review brief Q-17 — facet: test-coverage

You review ONE facet of card Q-17. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to switch between connections and databases from one tree, so that I never go through a connections dialog.

## Scope

- `src/ui/app/**`: left panel = `conn_tree::show_tree`, profile form as modal, tab dots, database selector in the bar

## Out of scope

- Redis (Q-23)

## Acceptance criteria

- [ ] the connection manager window is gone; the left panel always shows the tree (also with no connection open)
- [ ] tree actions: Connect opens the link; NewQuery opens a tab bound to the profile (connecting if needed); Edit/New/Duplicate open `ProfileForm`; Delete asks for confirmation and closes its link; Disconnect closes the link (all tested on the action handler)
- [ ] `TreeAction::Explorer` goes to that profile's link (an OpenTable opens the table tab bound to that profile)
- [ ] tab titles start with a dot in their profile's colour; a tab with no profile shows a weak dot
- [ ] the connection bar's database becomes a ComboBox of that link's databases; choosing one sends `UseDatabase` on that link
- [ ] Ctrl+T opens a new tab bound to the active tab's profile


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

# Q-17 review — test-coverage (r2)

`cargo test -q`: 808 passed, 0 failed.

r1 findings 1, 2, 3 and 5 are closed: form contents per action, Explorer `Send` / `InsertSql` / `ScriptDefinition` / `ToggleFavorite` / `SetConfirmWrites` on a connection that is not on screen, two-profile dot test with a custom `color`, refused delete keeps the link. Each new test fails under the old active-tab routing.

## Findings

1. `src/ui/app/tests/tree.rs:496` (`the_bar_offers_the_databases_of_its_own_connection`): r1 finding 4 is only half closed. The bar under test belongs to erp (97), which is both the active link and the last one `drain_events` walks (`src/ui/app.rs:351` follows `self.links` order: shop, then erp). The two likely ways to key the list wrong still pass:
   - one shared list that each answer overwrites. erp's answer lands last, so the bar shows `ledger` and no `archive`.
   - storing every answer under the active profile instead of the event's `profile_id`. Same result.

   The comment names this bug ("a database list kept under the wrong connection"), but the test cannot catch it. Fix: `app.tabs.select(0)` before line 535 and check shop's bar (`archive` offered, `ledger` not). Or check both bars.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
