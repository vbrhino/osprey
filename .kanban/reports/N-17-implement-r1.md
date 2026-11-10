# N-17 — implement report (r1)

## Changed files

- `src/ui/profiles.rs` (only file touched, committed as `b5a039e`)

Public surface is exactly `architecture.md`: `ProfileAction { Connect(Profile), Save { profile, password }, Delete(i64) }`,
`ProfileManager { new, set_profiles, set_error, show }`, `grouped`, `environment_color`.
Private state `profiles / selected / form / error`, private `Form { profile, password, confirm_delete, error }`,
private helpers `open_form`, `show_list`, `show_form`, `new_profile`, `validate`. No new dependency, no `#[allow(..)]`,
no `unwrap`/`expect`.

## Acceptance criteria

- `grouped` — sorts by `(folder, environment, name)`, one group per folder; an empty folder is labelled `(no folder)`
  (a `&'static str`, so the `&str` return type holds it) and sorts first.
- List — `CollapsingHeader` per folder (default open), row = selectable name + env label in `environment_color` +
  `RO` when `cfg.read_only`. Click selects, double-click or the `Connect` button → `Connect(profile)`.
  The list sits in a vertical `ScrollArea`; `New`/`Edit`/`Delete`/`Connect` under it; `set_error` message in red below that.
- `New` → `new_profile()`: name/folder/host/user empty, `port 1433`, `database None`, `environment Local`,
  `trust_cert`/`encrypt`/`read_only` on.
- `Edit` → form on the selected profile, `password` empty; `Save` returns `password: Some(..)` only when the field
  was typed in, else `None`. Password field is `.password(true)`, hint "keeps the stored password" when editing.
- `Save` → private `validate`: non-empty trimmed name, then `crate::ui::connect::validate(&profile.cfg)`;
  on failure the reason goes in `form.error` and is drawn in red, nothing is returned.
- `Delete` → opens the form for the selected profile with `confirm_delete`; the form shows
  `Delete <name>?` with Yes/No; Yes → `Delete(id)` (a profile without an id closes the form and returns nothing),
  No → clears the flag.
- `environment_color` — Local grey (140), Dev green, Test yellow, Acceptance orange, Production red; all five distinct.
- Layout — `ui.columns(2, ..)`: left list + buttons, right the form (or "Select a profile, or press New.").
  Environment is an `egui::ComboBox` over `Environment::ALL`, both the selected text and the entries coloured.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy `Finished dev profile` with no warnings; `cargo test -q` →
181 passed, 0 failed, 3 ignored (unit/doc), 22 ignored (tests/live.rs), 2 passed (example).
The three new tests: `folders_come_out_sorted_with_the_folderless_profiles_first`,
`profiles_in_a_folder_follow_environment_then_name`, `every_environment_is_drawn_in_its_own_colour`.

## Decisions worth a look

- **Save closes the form.** The brief says the password field is cleared after `Save`; closing the form clears it
  and also stops a second `Save` from inserting a duplicate row while the profile still has `id: None`
  (the manager never learns the new id until `set_profiles`). `Edit` always reopens with an empty password.
- **`New`/`Edit` are disabled while a form is open** so an open edit is not silently replaced; `Delete`/`Connect`
  need a selection.
- **Database box**: blank → `database: None` (the login's default), typed text kept as typed, same as `connect.rs`.
- The form's action mapping (Save/Cancel/Yes/No → `ProfileAction`) is kept inline in `show_form`, per the brief.

## Left open

- No wiring: `ui/app.rs` still shows `ConnectForm`. N-19 must call `set_profiles` after a save/delete,
  `set_error(..)` for keychain/connect failures, take the password from the keychain for `Connect`,
  and on `Save` write the profile plus `secrets::set_password` only when `password` is `Some`,
  and `secrets::delete_password` on `Delete`.
- Per the brief the form is drawing code and exempt from tests, so the `New`-defaults and
  confirmation criteria have no test; only `grouped` and `environment_color` are covered.
- No "test connection" button and no import/export (out of scope).

KANBAN-DONE N-17
