# Q-16 — implement r2

Rework round 2: the test-coverage findings. One file changed: `src/ui/conn_tree.rs` (+194/−13,
17 tests). No public item, signature or behaviour changed.

## Findings → what covers them now

| # | Finding | Now covered by | Mutation that proves it |
|---|---------|----------------|-------------------------|
| 1 | click on name/arrow of an **open** profile asks nothing | new `a_click_on_an_open_profile_asks_for_nothing` | dropping `!open &&` from the click branch → fails (also `a_branch_the_user_collapses_stays_collapsed`) |
| 2 | folders collapsible | new `a_folder_hides_its_profiles_when_collapsed` (click header → names gone, click again → back) | `default_open(true)` → `false` → fails |
| 3 | environment pill | extended `a_row_carries_its_colour_its_lock_and_its_plugs` with `Environment::label()` texts | removing `theme::pill(..)` → fails |
| 4 | every menu entry maps to its own action | new `each_menu_entry_asks_its_own_action`: clicks New query, Connect, Edit, Duplicate, Delete (closed profile) and Disconnect (open one), asserting action **and** id; `TreeActionKind` extended with Connect/NewQuery | `Edit` wired to `TreeAction::Duplicate` → fails |
| 5 | folderless folder asks `New { folder: "" }`, not the label | new `the_folderless_menu_asks_for_a_connection_in_no_folder` | menu asking for the display label `"(no folder)"` → fails |
| 6 | filter matches anywhere in the name, and a filter longer than the name | extended grouping test: `folders("rders")`, `folders("dev")`, `folders("orders dev and more")` empty | `named` reduced to prefix-only `starts_with` → fails |
| 7 | a branch the user collapsed stays collapsed | new `a_branch_the_user_collapses_stays_collapsed` (arrive → auto-open, click arrow → next frame no "Databases") | `if open { state.set_open(true) }` instead of `connection_arrived` → fails |
| 8 | double-click on a **closed** profile | extended `a_double_click_on_a_profile_asks_for_a_query_on_it`: first click `Connect(3)`, second `NewQuery(3)` and no second connect | removing the `double_clicked` branch → fails |

The closed-profile half of finding 8 runs in a second `egui::Context`: egui counts clicks over the
frames of one context, so the clicks of the open-profile half would turn the next pair into a
triple-click and no double at all (that is what the first attempt hit).

## Also applied (code-guidelines r1, accepted but cheap)

- `profile.folder.clone()` per folder per frame → borrow `&str`, `to_owned()` only at push time.
- `ui.label(egui::RichText::new(icons::LOCK))` → `ui.label(icons::LOCK)`.

## Left open / not applied

- `TreeAction::OpenKey` kept: the brief's constraints say it exists and nothing returns it yet
  (Q-22/Q-23), and the architecture review says keep it; the code-guidelines note to drop it
  conflicts with the brief, so the brief wins.
- `current_db: impl Fn(i64) -> Option<String>` allocates per open profile per frame; the signature
  is fixed by the brief, so `Option<&str>` is a Q-17/architecture decision, not mine.
- `TREE_HEIGHT` (240 px) for the embedded object tree unchanged — architecture called it layout
  taste; Q-17 can give the explorer the panel's remaining height when it wires the panel.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy finished with no warnings; lib `768 passed; 0 failed; 5 ignored` (was 763 — five new
tests); integration targets 43 ignored / 2 passed as before. Committed on `kanban/Q-16` as
`7685c0b Q-16: cover open-profile clicks, folder collapse, pills, menu entries and mid-name filter`
(not pushed).

KANBAN-DONE Q-16
