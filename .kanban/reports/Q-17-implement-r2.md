# Q-17 — implement, round 2

Rework of the round-1 findings: two routing bugs the reviewers found, the `DEFAULT_PORT` note, the
per-frame copies, and the five test gaps.

## Code

**architecture 1 — `ExplorerAction::InsertSql` landed on the tab on screen**
`src/ui/app/panels.rs` — `apply_explorer_action` now calls `focus_link(profile_id)` before typing
the SQL, so "Select top 1000" under profile A goes to a tab that runs on A (a new tab when the tab
on screen belongs to another connection). `focus_link` (`src/ui/app/connection.rs`) became
`pub(super)` for that; no new public items.

**architecture 2 — a definition answer opened a tab of the active tab's profile**
`src/ui/app/panels.rs` — `show_definition(profile_id, text)` opens with `tabs.add_for(Some(profile_id))`;
`src/ui/app.rs` `drain_events` passes the `profile_id` of the `Event::Definition` it is filing.

**architecture 3 — `DEFAULT_PORT`**
`src/ui/app/connection.rs` — the doc now says it mirrors what the profile form pre-fills for a SQL
Server connection. Left as a private constant: making `default_port` in `ui/profiles.rs` public
would add an item the architecture does not list.

**architecture 4 — per-frame copies**
- `src/ui/app/view.rs` `show_connection` borrows the connection's database list (`&[String]`) instead
  of cloning it; `database_picker` takes the slice.
- `src/ui/app/panels.rs` `show_editor` reads the colour straight from `self.profiles` through a split
  borrow; the `profile_colours` map and the `HashMap` import are gone.
- `show_panels` keeps its `HashMap<i64, String>`: `conn_tree::show_tree` takes `links: &mut [Link]`,
  so the tree cannot also hand its databases out immutably. A comment says why.

## Tests

`src/ui/app/tests/tree.rs` (+7, one rewritten):

- `the_form_holds_the_profile_the_tree_opened_it_for` replaces
  `new_edit_and_duplicate_open_the_form`: it reads the form's drawn fields — New shows the folder
  its button was clicked in and no name, Edit shows the profile's name and folder under
  "Edit connection", Duplicate shows the original's fields under "New connection".
- `expanding_a_node_asks_the_connection_its_tree_hangs_under` — two links, tab 0 active,
  `Explorer { profile_id: other, Send(Explore{Schemas}) }`: the ask is on the other channel only.
- `a_select_from_a_tree_is_typed_into_a_tab_of_that_connection` — the SQL lands in a tab bound to the
  tree's profile.
- `a_definition_answer_opens_a_tab_of_the_connection_it_was_asked_for` — the source tab is bound to
  the profile the ask went to.
- `the_bar_offers_the_databases_of_its_own_connection` — two connections each answering their own
  `Databases` ask; the bar on screen offers its own list and not the other's.
- `a_star_clicked_in_a_tree_belongs_to_that_connection` and
  `the_confirm_writes_switch_of_a_tree_belongs_to_that_connection` — the star and the switch are read
  back into the clicked connection's link, not the one the tab on screen runs on.
- `a_delete_the_store_refuses_leaves_the_connection_open` — `app_on_channels(None, Some(NOT_SAVED))`,
  `app.delete(STORED_PROFILE)`: the link stays open and the status line says why.

`src/ui/app/tests/tabs.rs` — `a_tab_in_the_strip_carries_the_colour_of_its_profile` now uses two
connections, one profile with a picked `color` and one on its environment colour, and asserts both
dots: a dot taken from the connection on screen, or from the environment alone, fails it.

Every new test was probed against the code it guards (fix reverted, test run, fix restored): the
definition tab, the inserted SQL, the `Send` routing, the `databases` key, the delete order, the dot
colour, the form contents and the star/confirm-writes routing each failed with the old code and pass
with the new.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
fmt and clippy clean, `cargo test -q`: **808 passed, 0 failed, 5 ignored** (round 1: 801).

Commits on `kanban/Q-17`: `0b88c2f` (explorer SQL and definition routing), `b33022b` (the tests
above), `21c7f66` (star and confirm-writes routing). Nothing pushed.

## Left open

- `TreeAction::OpenKey` opens a key tab but is untested: the Redis key tree is Q-23's card.
- `ExplorerAction::InsertSql` opens a new tab when the tab on screen belongs to another connection;
  it never overwrites the buffer the user was typing. If the round table prefers "ask first", that
  is a one-line change in `apply_explorer_action`.
- `databases` is still a map parallel to the link's `Explorer` cache (no getter on `Explorer`, `Link`
  outside this card); cleared on connect and close, refilled on the `Databases` answer.

KANBAN-DONE Q-17
