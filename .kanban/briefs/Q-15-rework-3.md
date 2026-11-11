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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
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



