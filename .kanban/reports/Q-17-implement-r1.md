# Q-17 — implement, round 1

The connections tree is the side panel: `Panel::left("connections")` always draws it, the
connection-manager window is gone, and every action the tree asks for is answered for the profile
it was asked for.

## What landed

### The window is gone, the tree is the left panel

- `App::show_connections` deleted (`src/ui/app/view.rs`); `App::show_panels`
  (`src/ui/app/view.rs:335`) always shows `Panel::left("connections")` with
  `conn_tree::show_tree`, open or not, and `Panel::right("side")` with the query log / AI.
  `EXPLORER_WIDTH` is now `CONNECTIONS_WIDTH` (`src/ui/app/view.rs:35`).
- `ProfileManager` (window, `shown`, `active`, `ProfileAction`, its `show` and its tests) deleted
  from `src/ui/profiles.rs`. `ProfileForm`, `profile_color`, `environment_color`, `new_profile`
  and the profile helpers stay.
- The app holds the profiles itself: `profiles: Vec<Profile>`, `profile_error`, `profile_form`,
  `deleting`, `tree_filter`, `databases: HashMap<i64, Vec<String>>` (`src/ui/app.rs:140-154`).
  `reload_profiles` (`src/ui/app/connection.rs`) reads them back after every save/delete and after
  a worker starts; a store that cannot be read says so in the status line.
- `App::draw` (`impl eframe::App`) no longer opens a window when `links.is_empty()`; it opens the
  profile form and the delete question instead.

### Tree actions, on one handler

`App::apply_tree_action(TreeAction)` (`src/ui/app/connection.rs:302`) is the only place a
`TreeAction` is answered:

| action | effect |
| --- | --- |
| `Connect(id)` | `connect(saved_profile(id))` |
| `Disconnect(id)` | `disconnect_link(id)` — `Command::Disconnect` on that link, then `close_link` |
| `NewQuery(id)` | connects first when it has no link (`open_connection`), then `tabs.add_for(Some(id))` |
| `New{folder}` / `Edit(id)` / `Duplicate(id)` | `profile_form = Some(ProfileForm::new(..))`, `Duplicate` clears the id |
| `Delete(id)` | `deleting = Some(id)`; the modal answers |
| `Explorer{profile_id, action}` | `apply_explorer_action(profile_id, action)` |
| `OpenKey{profile_id, key}` | `tabs.open_key(profile_id, key)` |

`show_profile_form` (`:343`) and `show_delete_question` (`:358`) are driven from `App::draw`.
`save` / `delete` write the row and the keychain password, then `reload_profiles`; `delete` closes
the link once the row is gone.

### Explorer actions carry their profile

`apply_explorer_action(profile_id, action)` (`src/ui/app/panels.rs`) sends `ExplorerAction::Send`
through `send_to(profile_id, ..)`, and `open_table_tab` / `toggle_favorite` / `request_definition`
/ `set_confirm_writes` all take the profile id instead of asking the active tab. The table tab a
tree click opens is bound to that profile, so the SELECT it generates runs on that connection.

### Tab dots

`Tabs::show_bar(ui, color_of)` (`src/ui/tabs.rs`) starts every title with `colour_dot`
(`src/ui/tabs.rs:409`): `profile_color(profile)` for the profile the tab is bound to,
`ui.visuals().weak_text_color()` for a tab bound to no profile the app knows. The app feeds it
`profile_colours(&self.profiles)` (`src/ui/app/panels.rs:22`).

### Database selector

The bar's database label is now `database_picker` (`src/ui/app/view.rs:678`): a `ComboBox` over
`self.databases[profile_id]`, filled from the `Event::Explored { node: Node::Databases }` answer
`drain_events` already receives (`src/ui/app.rs:379`), cleared when the link closes. Picking one
sends `Command::UseDatabase` on that link.

### Ctrl+T

`show_editor` (`src/ui/app/panels.rs:225`) consumes `Ctrl+T` before the strip is drawn and calls
`tabs.add()`, which binds the new tab to the active tab's profile.

## Tests

`cargo test`: **801 passed, 0 failed, 5 ignored** (was 786 before this card).

New / rewritten, all on the action handler or the drawing, never on a window:

- `src/ui/app/tests/tree.rs` (new, 10 tests): `Connect` opens the link; `NewQuery` on a closed
  profile opens a tab bound to it and connects it first; `NewQuery` on an open profile adds a tab
  and reuses its link; `New`/`Edit`/`Duplicate` open the form; `Duplicate` saves a row of its own;
  `Delete` asks, and Yes closes the connection and removes the row; No removes nothing and ends the
  question; `Disconnect` closes only that link and asks only that thread to hang up; a table opened
  in a tree runs on the connection it hangs under; the bar's picker lists that connection's
  databases and sends `UseDatabase` on that link; Ctrl+T opens a tab bound to the tab it came from.
- `src/ui/app/tests/tabs.rs`: `a_tab_in_the_strip_carries_the_colour_of_its_profile` — the circle
  drawn in the editor strip is filled with the profile's colour.
- `src/ui/tabs.rs`: `a_tab_starts_with_a_dot_in_its_profiles_colour` — coloured dot for a profile,
  weak dot for `NO_PROFILE`.
- `src/ui/app/tests/connection.rs`: the manager tests are rewritten onto `apply_tree_action`
  (`connecting_from_the_tree_opens_its_link`, `the_tree_lists_the_profiles_the_store_holds`,
  `a_new_connection_starts_on_the_folder_its_button_was_clicked_in`,
  `duplicating_a_profile_saves_a_copy`, `deleting_a_profile_removes_its_row_and_its_password`,
  `saving_without_a_store_says_why_nothing_is_saved`); the window tests
  (`the_manager_lists_the_profiles_the_store_holds`, `the_manager_offers_to_connect`,
  `the_manager_holds_the_form_for_the_profile_it_was_opened_on`,
  `the_manager_closes_when_a_connection_opens`, `the_manager_lists_the_profiles_while_no_connection_is_open`)
  are dropped — the panel tests below cover what they proved.
- `src/ui/app/tests/panels.rs`: `the_left_panel_is_the_connections_tree` (open and closed),
  `the_tree_holds_the_filter_box_of_the_side_it_belongs_to`,
  `the_tree_lists_the_databases_of_its_connection` (per profile), width tests on
  `CONNECTIONS_WIDTH`.
- `src/ui/app/tests/mod.rs`: `app_on_workers` seeds the stored profile only when the store does not
  already hold that id, so a test that saves its own profile under id 1 keeps it.

## Verification

```
cargo fmt --check                                   clean
cargo clippy --all-targets -- -D warnings           clean
cargo test -q                                       801 passed; 0 failed; 5 ignored
```

## Notes / residual risk

- `TreeAction::OpenKey` opens a key tab; the Redis key tree itself is Q-23's card, so that path is
  wired but not exercised by a test yet.
- `ExplorerAction::InsertSql` still writes into the buffer of the tab on screen, even when the
  click came from another profile's tree — that is where the user is typing.
- The profile form and the delete question are `egui::Modal`s, so they need a frame or two before
  their buttons are clickable; the tests settle them with `frame_of` first.
- `databases` is only filled after the `Databases` ask answers; a bar drawn before that shows the
  current database alone.

KANBAN-DONE Q-17
