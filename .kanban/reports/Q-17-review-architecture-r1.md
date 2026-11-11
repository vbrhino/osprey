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

VERDICT: rework
KANBAN-DONE Q-17
