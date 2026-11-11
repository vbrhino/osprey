# Q-15 — App: several open connections, routed by tab

You implement card Q-15 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-15-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Replace `App.link: Link` by `App.links: Vec<Link>` as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md` (section Connections tree).

## Constraints
- `src/ui/app.rs` is the struct, `new`/`with_worker`, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing (move, don't add, there).
- Commit after every step that builds, so a timeout keeps the progress.
- `Link.profile` becomes `Profile` (not Option): a link exists only for an open profile.
- Helper `fn active_link(&self) -> Option<&Link>` / `_mut`, by the active tab's `profile_id`.
- Until Q-17 the connection manager window still opens profiles; "Connect" from it opens (or focuses)
  that profile's link and binds the active tab to it if the tab has no profile, else opens a new tab.

## Boundaries
`src/ui/app.rs`, `src/ui/app/**`, `src/ui/link.rs`.

## Acceptance criteria
- [ ] connecting profile B while A is open keeps A open; each has its own worker (tests spawn fakes through an injected spawner `Box<dyn FnMut() -> WorkerHandle>` in `with_worker`)
- [ ] `drain_events` drains every link; rows of B's query land in B's tab while A's query runs (tested)
- [ ] the connection bar, history, favorites, confirm-writes, catalog, completion, palette and AI context follow the active tab's link (tested: switching tabs switches the history list)
- [ ] Run in a tab bound to a profile that is not open connects it first and runs when `Connected` arrives (tested)
- [ ] the confirm and override dialogs remember the profile id and send to that link only (tested: switching tabs while the dialog is open still sends to the original link)
- [ ] Disconnect closes only the active link; its tabs keep their results (`Tabs::disconnected`)
- [ ] on exit every link's worker is shut down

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

## Overseer steer (round 2)
The previous session committed the implementation (`20de084`) and the adapted tests (`197b766`), then
stopped without a report. `build` is merged in. Finish the card; do not redesign it. Open items:
- `cargo clippy --all-targets -- -D warnings`: collapsible `if` at `src/ui/app.rs:454`, `src/ui/app/run.rs:315`,
  `src/ui/app/view.rs:249`; `open_link` in `src/ui/app/tests/mod.rs:232` is unused (use it or delete it).
- 5 failing tests: `panels::a_late_answer_after_a_disconnect_is_not_taken_into_the_tree`,
  `panels::a_new_connection_starts_the_tree_over_and_a_disconnect_empties_it`,
  `run::a_plan_request_in_a_tab_of_another_connection_is_refused`,
  `run::a_run_in_a_tab_of_another_connection_is_refused` (panic at `tests/mod.rs:261`),
  `tabs::a_definition_answer_opens_a_new_tab_titled_after_the_object`.
  Decide per test whether the code or the test is wrong against the architecture; fix that side.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# Q-15 review — architecture (r1)

Scope: `git diff build...HEAD` (5 commits). `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (787 passed).
Threading holds: one `worker::spawn` per link via the injected `Box<dyn FnMut() -> WorkerHandle>`, `try_recv` per link per frame, `std::sync::mpsc` only, dropped link = dropped sender = worker loop ends, `on_exit` sends `Shutdown` to every link. No new traits/generics in production code.

## Findings

1. `src/ui/app.rs:447-448` — `Event::ContextChanged` of any link loads that link's history into the single `HistoryPanel`, whether or not the link is the active tab's. `sync_shown_link` (`view.rs:372`) does not fix it: `shown` already equals the active profile, so it returns early. Scenario: B runs a script with `USE other` (or a cancel reconnects, or B is still connecting when the user clicks back to A's tab), B's `ContextChanged` arrives while A's tab is on screen, and A's tab now shows B's query log until the next tab switch. Why it matters: it breaks architecture.md:737 ("history … follow[s] the active link") and AC 3. Fix: in `ContextChanged`, reload history only when `Some(profile_id) == self.shown` (or the active profile). The same applies to the global `use_error` that a background link sets or clears at `app.rs:427,440,467`.
2. `src/ui/app/connection.rs:75-86` — `with_link` takes the link out of the `Vec` and puts it back so the closure can also get `&mut Self`, but none of the 7 callers uses that argument (`|_, link|` everywhere). It is an abstraction nobody needs. It also does a Vec remove/insert for every event, `Rows` batches included (`app.rs:491`), and while the closure runs, `self.link(profile_id)` would wrongly return None. Fix: replace it with `link_mut(profile_id).map(|link| …)`.
3. `src/ui/app/view.rs:275` + `view.rs:300-310` — `show_tab`'s `bool` is ignored. If the question's tab no longer exists, the loop leaves the *last* tab active, and `send_run` starts the confirmed script there whenever that tab is unbound or belongs to the same profile (`Tabs::start` accepts a `None`-profile tab). The modal makes this hard to reach, but the confirm path should rely on the invariant, not on the modal. Fix: `if !self.show_tab(question.tab) { return; }`. Separately, `self.tabs.saved().len()` clones every tab's buffer only to get a count. Use the strip's length, or a `Tabs` lookup by id in the card that owns `tabs.rs`.
4. `src/ui/app.rs:150-156`, `connection.rs:47-61` — `active: Option<i64>` mirrors `tabs.active().profile_id`, and `active_profile_id(&mut self)` is called for its side effect (`app.rs:662`, `view.rs:305`) to refresh it. `active_link()` reads a value that can be stale, which is the failure mode behind finding 1. Fine as a borrow-split workaround (`Tabs::active` is `&mut`), but `active_link()` should then read only from points that are known to be fresh. Document that, or derive the value through a `&self` getter on the tab. Non-blocking.
5. `src/ui/link.rs:26-29`, `src/ui/conn_tree.rs:240,334` — files outside the card's scope (`ui/link.rs` = Q-13, `ui/conn_tree.rs` = Q-16) are edited. The change (`profile: Option<Profile>` → `Profile`) brings `Link` in line with architecture.md:897, and the `conn_tree.rs` edit only keeps the code compiling. Acceptable, but the card should say so explicitly so Q-16 does not undo it. Non-blocking.





### test-coverage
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



