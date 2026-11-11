# Review brief Q-15 — facet: test-coverage

You review ONE facet of card Q-15. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to keep several connections open and switch between them by switching tabs, so that I move between databases without reconnecting.

## Scope

- `src/ui/app.rs` + `src/ui/app/**`: `links: Vec<Link>` keyed by profile id, active link = active tab's

## Out of scope

- the tree UI (Q-16, Q-17)
- Redis (Q-23)

## Acceptance criteria

- [ ] connecting profile B while A is open keeps A open; each has its own worker (tests spawn fakes through an injected spawner `Box<dyn FnMut() -> WorkerHandle>` in `with_worker`)
- [ ] `drain_events` drains every link; rows of B's query land in B's tab while A's query runs (tested)
- [ ] the connection bar, history, favorites, confirm-writes, catalog, completion, palette and AI context follow the active tab's link (tested: switching tabs switches the history list)
- [ ] Run in a tab bound to a profile that is not open connects it first and runs when `Connected` arrives (tested)
- [ ] the confirm and override dialogs remember the profile id and send to that link only (tested: switching tabs while the dialog is open still sends to the original link)
- [ ] Disconnect closes only the active link; its tabs keep their results (`Tabs::disconnected`)
- [ ] on exit every link's worker is shut down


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

# Q-15 review — test coverage (r2)

Scope: `git diff build...HEAD`, with focus on `7a86f04..HEAD` (round-1 fixes). `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (793 passed, 5 ignored; integration 2 passed, 43 ignored).

All five r1 findings are closed:
- r1-1: `connection.rs` disconnect test asserts `Disconnect` on the shop worker only.
- r1-2: `connecting_an_open_profile_reuses_its_link_and_its_worker`.
- r1-3: `a_held_run_does_not_start_in_a_tab_the_user_switched_to` (`tabs.add()` inherits profile 49, so dropping the guard would send `Execute`) and `a_held_run_dies_with_the_connection_that_never_opened`.
- r1-4: `answering_an_override_after_switching_tabs_allows_the_write_on_that_connection_only`.
- r1-5: `a_confirmed_run_starts_in_the_tab_that_asked_and_not_the_tab_on_screen` plus `TAB_GONE` in the closed-tab test.

## Findings

1. `src/ui/app.rs:434-438, 481-483` and `src/ui/app/panels.rs:66-71`: round 1 added `is_active` guards so a background link leaves the window's error state alone. Untested guards:
   - `Connected`: clearing `use_error`, `settings_error` and `definition_error`.
   - `UseFailed`: setting `use_error`.
   - `reload_favorites`: setting and clearing `favorites_error`.
   - `load_confirm_writes`: `settings_error` (`run.rs`).

   Only the history guard has a test (`panels.rs:236`). Every `UseFailed` test (`catalog.rs:218,235`, `panels.rs:407,778`) runs on a single connection. Why it matters: dropping any of these `is_active` checks passes the suite. The user would then see "cannot use X: …" on the status line for a connection they are not looking at, or a background reconnect would silently wipe the error of the tab on screen. That is AC 3 ("the connection bar … follow the active tab's link") for the status line. Fix: one two-connection test. With tab A on screen, B's `UseFailed` must not reach the status line, and B's `Connected` must not clear A's `use_error`.

2. `src/ui/app/tests/gate.rs:467-470`: the assertion `!app.link(58)…override_on` checks a link that was just connected, and new links start with `override_on: false`. It only fails if `connect` copied the override from another link, which is not a plausible bug. Why it matters: it reads as coverage of "the override stays on its own link" without testing it. Fix: tick the override on 58 before answering A's question and assert it survives, or drop the assertion.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
