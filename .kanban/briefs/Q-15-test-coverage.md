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

# Q-15 review — test coverage (r1)

Ran: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: all green (787 passed, 5 ignored; 2 integration passed, 43 ignored).

## Findings

1. `src/ui/app/tests/connection.rs:684` (`disconnecting_closes_the_active_connection_and_keeps_the_results_of_its_tabs`): no assertion on which worker gets `Command::Disconnect`. The test drops `_sent_shop`/`_sent_orders` and sends the shop worker's `Disconnected` itself, so the app's own part (`disconnect()` → `send_to(active_profile_id)`, `connection.rs:144`) is never checked. Why it matters: if `disconnect` sent to the wrong link (the last one, or all of them), this test still passes. The worker would close the other connection, or both, and the AC "Disconnect closes only the active link" would be broken with nothing failing. Fix: assert that `sent_shop` got `Disconnect` and `sent_orders` got nothing.

2. `src/ui/app/connection.rs:178` (connecting a profile that is already open → `focus_link`, no new worker): untested. Why it matters: this is the edge of AC 1. A regression that opens a second link, or replaces the link for the same profile id, would drop the running query and orphan its worker. `link(profile_id)` lookups would also hit the first of two duplicates. Fix: a test that connects profile A twice and asserts `links.len() == 1`, `workers.last()` is None after the second connect, and A's session survives.

3. `src/ui/app/run.rs:223` (`run_pending`): only the success path is tested (`run.rs:132`). Neither guard has a test:
   - the user switches to another tab before `Connected` arrives. The run must not start in the tab on screen (`active.id != held.tab`).
   - the connection fails, or disconnects, before it is ready. `close_link` clears `pending` (`connection.rs:132`), so a later connection of the same profile must not fire the stale run.

   Why it matters: both are AC 4 edge cases. If they broke, a script would run in a tab or session the user did not run it in (`run_pending` has a Production gate, but the rows would still go to the wrong buffer). That is the same class of bug the card guards against for the confirm dialog. Fix: one test per guard. Each asserts `no_run_sent` after the `Connected`/`ContextChanged` drain.

4. `src/ui/app/tests/gate.rs:377`: the tab-switch test covers only the Production write question (`allow_write: false`). The override question (read-only connection, `ConfirmKind::Override` → `allow_write: true`) after a tab switch is not covered. `override_on` is per link, and nothing checks that a tick on A's tab leaves B's run without the override. Why it matters: AC 5 names "the confirm and override dialogs". The override is the path that lets a write through. Lower priority because it shares `show_confirm`'s `question.profile_id`. Fix: extend the test, or add a variant on a read-only profile that asserts `allow_write: true` arrives on the original worker only.

5. `src/ui/app/tests/run.rs:58` (`a_question_whose_tab_is_closed_runs_in_no_tab`): only covers the case where the tab now on screen belongs to another connection. `show_tab`'s `false` result is ignored in `view.rs:275`. If another tab of the same connection is on screen, the agreed script runs in that tab, and no test pins whether that is intended. Why it matters: the test name promises "runs in no tab", but the code only refuses because of the profile mismatch. Fix: decide the behaviour and add the same-connection case.

No test was found that catches no bug. The rewritten tests (`panels.rs:122`, `run.rs:58`, `run.rs:169` with colliding per-session query ids, `run.rs:407` on real threads) each target a concrete misrouting.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
