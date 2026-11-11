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

VERDICT: rework
KANBAN-DONE Q-17
