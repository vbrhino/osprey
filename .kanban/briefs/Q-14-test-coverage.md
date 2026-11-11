# Review brief Q-14 — facet: test-coverage

You review ONE facet of card Q-14. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want every query tab to belong to one connection and to run alongside tabs of other connections, so that I can work on two servers at once.

## Scope

- `src/ui/tabs.rs`: `Tab.profile_id`, `Tab.key`, `add_for`, `open_key`, `open_table(profile_id, ..)`, `start/running/finish/disconnected` per profile
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- the app routing (Q-15)

## Acceptance criteria

- [ ] `add_for(Some(p))` adds an active tab bound to `p`; `saved()`/`new(saved)` round-trip `profile_id`
- [ ] two profiles can each have a running tab at once; `running(p, q)` finds only the tab of that pair; `finish(p)` ends only that profile's run
- [ ] `start(p, q)` on a tab bound to another profile is refused (returns false; tested) — signature `pub fn start(&mut self, profile_id: i64, query_id: u64) -> bool`
- [ ] `open_table(p, ..)` and `open_key(p, key)` reuse only a tab of the same profile (same table on two profiles = two tabs)
- [ ] `disconnected(p)` ends p's running tab with status Failed("disconnected") and keeps results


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

# Q-14 review — test-coverage r1

`cargo test -q`: green. All 5 acceptance criteria have a failing-if-broken test. Gaps below.

Findings:

1. src/ui/app/run.rs:~183,~211 (`send_run`, `send_explain`) — new refusal path (status restored to `last`, `run_error = TAB_OF_ANOTHER_CONNECTION`, no `record`, no `Command` sent) has no test. Mutation: drop the `return`, the status restore or the `record` move and every test stays green. Need an app test: tab bound to profile 5, app connected as 0 → run → `run_error` set, `session.status` unchanged, history unchanged, nothing sent. Same for explain. Also `app.rs` `tab_profile_id` (id → 0 fallback) and the `Event::Disconnected` → `tabs.disconnected(profile_id)` wiring are only covered through APP_PROFILE = 0, i.e. never with a real id.
2. src/ui/tabs.rs `start` — a tab with `profile_id: None` is accepted (`is_some_and`), and stays None. Untested. Flip to `map_or(true, ..)`/`!= Some(profile_id)` and no test fails; the card never states the rule, but the unbound-tab case is the default state of every tab from `Tabs::new(Vec::new())` and of every test using `PROFILE`.
3. src/ui/tabs.rs `start` — `running.retain(owner != profile_id)` (a second start on the same profile replaces the first run entry) is untested. Remove the retain: `running(PROFILE, old_id)` keeps returning the old tab, and `finish` still clears both, so no test notices. Needs: start(p,1) on tab A, start(p,2) on tab B → `running(p,1)` is none.
4. src/ui/tabs.rs `close` — only single-entry `running` is tested. Two runs (one before, one after the closed index, plus one on the closed tab) are not: a bug that shifts/drops only the first entry, or retains by profile instead of index, passes. Add a close test with two running profiles.
5. src/ui/tabs.rs `disconnected` — no test for a profile with no running tab (must be a no-op, must not touch other profiles' tabs) or for a stale index (`get_mut` None). Cheap to add.
6. src/ui/tabs.rs `open_table`/`open_key` — a tab with `profile_id: None` (restored from a pre-Q-14 save) must not be reused; untested. Also `open_key` test asserts several things in one body but does not check `profile_id` of the reused tab, only the last active tab; fine, minor.
7. src/ui/tabs.rs `disconnected_ends_the_run_of_its_connection_and_keeps_its_rows` — pushes rows to `tabs.tabs[first].sets` directly after start; fine. No issue. (`add_binds_the_new_tab_...` only covers the `Some` branch; `add()` on an unbound active tab giving None is untested — trivial.)

Items 1 is the substantive gap (new behaviour outside tabs.rs with zero coverage); 2–6 are small.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
