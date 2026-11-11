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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# Q-17 review — architecture, round 1

Scope checked: `git diff build...HEAD` (4 commits). Files touched stay inside the brief's boundaries
(`src/ui/app/**`, `ui/profiles.rs` removal of `ProfileManager`/`ProfileAction`, `ui/tabs.rs` dot in
`show_bar`). No `Cargo.toml`, `lib.rs`, `mod.rs` change; no new public items beyond the `show_bar`
parameter the brief allows. Channels stay `std::sync::mpsc`; no blocking on the UI thread; store and
keychain calls only on discrete actions. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green
(801 passed).

## Findings

- `src/ui/app/panels.rs:93` — `ExplorerAction::InsertSql` writes into `self.tabs.active()` whatever
  profile that tab is bound to. With every open link's explorer now in the tree, "Select top 1000" under
  profile A while a tab of profile B is on screen puts A's `SELECT … FROM [db].[s].[t]` into B's tab; Run
  sends it to B's server. Violates AC "`TreeAction::Explorer` goes to that profile's link". Fix: show a
  tab of `profile_id` first (`focus_link(profile_id)`), then set the text.
- `src/ui/app/panels.rs:314` (`show_definition`) with `request_definition(profile_id, …)` at
  `panels.rs:291` — the request now goes to the tree's profile, but the answer opens via `self.tabs.add()`,
  bound to the *active* tab's profile. "Script definition" under A while B's tab is active yields a
  definition tab bound to B. Same AC. Fix: `drain_events` knows the `profile_id` of the event; pass it
  and use `add_for(Some(profile_id))`.
- `src/ui/app/connection.rs:25` — `DEFAULT_PORT = 1433` duplicates `ui/profiles.rs:254`
  `default_port(Kind::Mssql)`; `new_profile` moved out of `ui/profiles.rs` and now carries a second
  copy of a fact the form owns. Minor; the alternative (making `default_port` public) adds a public item
  the architecture does not list, so acceptable if left, but the comment should say it mirrors the form.
- `src/ui/app/view.rs:186` — `self.databases.get(&profile_id).cloned()` clones the database list every
  frame, and `show_panels` (`view.rs:337`) builds a `HashMap<i64, String>` of current databases every
  frame, `show_editor` (`panels.rs:232`) a colour map every frame. Off the grid hot path, so not a
  defect; borrowing (split borrows as `show_panels` already does) avoids it. Taste.

## Notes (no action)

- `App::databases` is parallel state to the link's `Explorer` cache; justified because `Explorer`
  exposes no getter and `Link` is fixed in `ui/link.rs` (outside the card). It is cleared on connect,
  close and refilled on `Explored { Databases }` — consistent.
- `disconnect_link`/`delete` drop the link at once; the worker exits on the closed channel
  (`db/worker.rs:126`). A query in flight runs to its end on that thread, as before.




### test-coverage
# Q-17 review — test-coverage (r1)

`cargo test -q`: 801 passed, 0 failed.

## Findings

1. `src/ui/app/tests/tree.rs:55` (`new_edit_and_duplicate_open_the_form`) — asserts only `profile_form.is_some()`. Its own comment names the bug "an Edit that opens the form of another profile", but the test cannot catch it: `Edit(82)` opening `ProfileForm::new(new_profile(..))`, or `New { folder }` dropping the folder, both still pass. Fix: assert the form holds profile 82 (Edit), `id == None` plus the copied fields (Duplicate), and `folder == "clients"` (New).

2. `src/ui/app/tests/tree.rs:212` — `TreeAction::Explorer` routing to a link that is not on screen is tested only for `OpenTable`. The commit changed `Send`, `ToggleFavorite`, `ScriptDefinition` and `SetConfirmWrites` from `sync_active_tab()` to the tree's `profile_id` (`src/ui/app/panels.rs:90`), but every one of their tests passes `APP_PROFILE` with that profile active, so they would pass under the old routing. `Send` is the most-used path (expanding a node of a second connection). Bug left uncaught: `Send` going back to `self.send(..)` (active link) sends the second server's `Explore` to the first. Fix: a test with two links, tab 0 active, `Explorer { profile_id: other, Send(Explore..) }` → command on `other`'s channel only.

3. `src/ui/app/tests/tabs.rs:1340` (`a_tab_in_the_strip_carries_the_colour_of_its_profile`) — one profile, no `color` override, one tab. Commit d04c3cb is about the dot coming from the *tab's* profile, yet this test also passes if the dot takes the active link's profile, or `environment_color` instead of `profile_color`. The `tabs.rs` unit test uses a fake `colour_of`, so the app-side mapping (`profile_colours`) is covered by this test alone. Fix: two saved profiles with different colours (one with a custom `color`), two tabs bound to them → two dots in their own colours.

4. `src/ui/app/tests/tree.rs:252` (`the_bar_lists_the_databases_of_its_connection...`) — the comment names the bug "a list taken from another connection", but there is only one connection, so a `databases` map keyed wrong, or not cleared on `Connected` / `close_link` (`src/ui/app.rs:463`, `src/ui/app/connection.rs:163`), still passes. Fix: second connection with other databases → its bar does not offer the first's; or reconnect → old list gone.

5. `src/ui/app/connection.rs:273` — commit 7199200 ("delete closes the link only once the row is gone") has no test. Every delete test succeeds at the store, so moving `close_link(id)` above the `delete_profile` error return still passes. Fix: `app_on_channels(None, Some(NOT_SAVED))` already holds a link to `STORED_PROFILE`; `app.delete(STORED_PROFILE)` → link still open, reason shown.

## Covered, no finding

- Tree always present with no connection: `the_panels_always_frame_the_editor_and_take_their_widths`.
- Connect / keychain / connect failure through `TreeAction::Connect`: `tests/connection.rs`.
- NewQuery (closed and open profile), Disconnect only that link, Delete Yes/No, Duplicate saves a row of its own, UseDatabase on pick, Ctrl+T bound to the active tab's profile: `tests/tree.rs`.
- Weak dot for a tab without a profile: `src/ui/tabs.rs` test.



