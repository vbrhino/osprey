# Q-14 — Tabs bound to a profile; running per connection

You implement card Q-14 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-14-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Bind tabs to profiles in `src/ui/tabs.rs` as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md`.

## Constraints
- Callers in `src/ui/app/*` pass the connected profile's id (`link.profile` id, `0` when the profile has
  none) — elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers). `start` returning false: the app reports `run_error` "this tab belongs to another connection".

## Boundaries
`src/ui/tabs.rs`; elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers).

## Acceptance criteria
- [ ] `add_for(Some(p))` adds an active tab bound to `p`; `saved()`/`new(saved)` round-trip `profile_id`
- [ ] two profiles can each have a running tab at once; `running(p, q)` finds only the tab of that pair; `finish(p)` ends only that profile's run
- [ ] `start(p, q)` on a tab bound to another profile is refused (returns false; tested) — signature `pub fn start(&mut self, profile_id: i64, query_id: u64) -> bool`
- [ ] `open_table(p, ..)` and `open_key(p, key)` reuse only a tab of the same profile (same table on two profiles = two tabs)
- [ ] `disconnected(p)` ends p's running tab with status Failed("disconnected") and keeps results

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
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




