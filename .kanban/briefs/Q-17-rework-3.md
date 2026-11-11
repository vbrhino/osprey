# Q-17 — App: connections tree as the side panel

You implement card Q-17 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-17-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Make the connections tree the side panel as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md` (sections Connections tree and Window layout).

## Constraints
- `src/ui/app.rs` is the struct, `new`/`with_worker`, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing (move, don't add, there).
- Commit after every step that builds, so a timeout keeps the progress.
- Remove `ProfileManager` use from the app; keep the type only if tests elsewhere need it, otherwise delete
  it from `src/ui/profiles.rs` with its tests.

## Boundaries
`src/ui/app/**`, `src/ui/profiles.rs` (removal), `src/ui/tabs.rs` (dot in `show_bar`).

## Acceptance criteria
- [ ] the connection manager window is gone; the left panel always shows the tree (also with no connection open)
- [ ] tree actions: Connect opens the link; NewQuery opens a tab bound to the profile (connecting if needed); Edit/New/Duplicate open `ProfileForm`; Delete asks for confirmation and closes its link; Disconnect closes the link (all tested on the action handler)
- [ ] `TreeAction::Explorer` goes to that profile's link (an OpenTable opens the table tab bound to that profile)
- [ ] tab titles start with a dot in their profile's colour; a tab with no profile shows a weak dot
- [ ] the connection bar's database becomes a ComboBox of that link's databases; choosing one sends `UseDatabase` on that link
- [ ] Ctrl+T opens a new tab bound to the active tab's profile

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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# Q-17 review — test-coverage (r2)

`cargo test -q`: 808 passed, 0 failed.

r1 findings 1, 2, 3 and 5 are closed: form contents per action, Explorer `Send` / `InsertSql` / `ScriptDefinition` / `ToggleFavorite` / `SetConfirmWrites` on a connection that is not on screen, two-profile dot test with a custom `color`, refused delete keeps the link. Each new test fails under the old active-tab routing.

## Findings

1. `src/ui/app/tests/tree.rs:496` (`the_bar_offers_the_databases_of_its_own_connection`): r1 finding 4 is only half closed. The bar under test belongs to erp (97), which is both the active link and the last one `drain_events` walks (`src/ui/app.rs:351` follows `self.links` order: shop, then erp). The two likely ways to key the list wrong still pass:
   - one shared list that each answer overwrites. erp's answer lands last, so the bar shows `ledger` and no `archive`.
   - storing every answer under the active profile instead of the event's `profile_id`. Same result.

   The comment names this bug ("a database list kept under the wrong connection"), but the test cannot catch it. Fix: `app.tabs.select(0)` before line 535 and check shop's bar (`archive` offered, `ledger` not). Or check both bars.



