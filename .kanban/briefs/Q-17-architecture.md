# Review brief Q-17 — facet: architecture

You review ONE facet of card Q-17. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to switch between connections and databases from one tree, so that I never go through a connections dialog.

## Scope

- `src/ui/app/**`: left panel = `conn_tree::show_tree`, profile form as modal, tab dots, database selector in the bar

## Out of scope

- Redis (Q-23)

## Acceptance criteria

- [ ] the connection manager window is gone; the left panel always shows the tree (also with no connection open)
- [ ] tree actions: Connect opens the link; NewQuery opens a tab bound to the profile (connecting if needed); Edit/New/Duplicate open `ProfileForm`; Delete asks for confirmation and closes its link; Disconnect closes the link (all tested on the action handler)
- [ ] `TreeAction::Explorer` goes to that profile's link (an OpenTable opens the table tab bound to that profile)
- [ ] tab titles start with a dot in their profile's colour; a tab with no profile shows a weak dot
- [ ] the connection bar's database becomes a ComboBox of that link's databases; choosing one sends `UseDatabase` on that link
- [ ] Ctrl+T opens a new tab bound to the active tab's profile


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
