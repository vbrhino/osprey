# N-17 — implement report (r2)

## Changed files

- `src/ui/profiles.rs` only — commit `66df61b` (on top of r1 `b5a039e`). Public surface unchanged.

## Architecture review (r1: rework)

- **`ProfileAction` Debug leaked the typed password.** Derives reduced to `Clone, PartialEq`; `Debug` is now
  hand-written like `ConnConfig`: `Save { profile, password }` prints `password: "***"` for `Some(..)` and
  `"kept"` for `None`. New test `a_debug_of_a_save_never_prints_the_password` asserts the text never contains
  the typed secret.
- **`Delete` replaced an open form and discarded an unsaved edit.** `Delete` is now enabled only when no form is
  open, or the open form already shows the selected profile; `ask_delete()` then sets `confirm_delete` on that
  form instead of rebuilding it. `New`/`Edit` stay disabled while a form is open.

## Code-guidelines review (r1: accept, findings taken)

- **`cfg.database.clone().unwrap_or_default()` every frame** — the `TextEdit` now edits
  `form.profile.cfg.database` directly through `get_or_insert_default()`, and after the grid the `Option` is
  `take()`n back to `None` when the box is blank. No `String` per frame, no extra `Form` field (the brief fixes
  the four fields).
- **`format!("Delete {}?")` every frame** — laid out as three labels (`Delete`, the name, `?`) in one row with
  4 px spacing; nothing is formatted per frame.
- **Save cloned the profile and the password** — the form is moved out with `self.form.take()`; the profile and
  the typed `String` are moved into `ProfileAction::Save`, not copied.
- **duplicated `profiles.iter().find(..)`** — one `selected_profile()` now serves the `Edit`/`Delete`/`Connect`
  buttons and `open_form`.
- **two-line test comments** — every test comment is one line again.

## Test-coverage review (r1: rework)

Added headless-frame tests, following the `editor.rs` precedent (`frame`/`click`/`press` helpers find the widget
by the text it drew and click its centre):

| AC | test |
|---|---|
| AC3 New defaults | `new_starts_read_only_on_the_local_port` — exact `Profile` equality: `read_only`/`trust_cert`/`encrypt` on, `Local`, port 1433, empty host/name/folder, empty password |
| AC4 password mapping | `an_edit_keeps_the_stored_password_and_a_typed_one_replaces_it` — Edit starts with `password == ""`, Save gives `password: None` and closes the form; a typed one gives `Some("secret")` |
| AC5 validation | `a_blank_name_is_not_saved` (whitespace-only name, reason in `form.error`), `a_named_profile_without_a_host_is_not_saved` (the `connect::validate` call still runs) |
| AC6 delete gate | `delete_asks_before_it_removes_the_profile` (the button yields no action, only `confirm_delete`; `Yes` → `Delete(1)`), `no_in_the_confirmation_removes_nothing` |
| no action per frame | `a_frame_without_a_press_asks_for_nothing` (empty and with an open form) |
| Debug redaction | `a_debug_of_a_save_never_prints_the_password` |

Side effect worth knowing: the list's `ScrollArea` is now `auto_shrink([false, true])`. With `[false, false]` it
filled the whole column, so the buttons were laid out past the clip rect — not painted at all in a headless
frame, and pinned to the very bottom of the panel in a window. The list now takes its content height and the
buttons follow it.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: `cargo fmt --check` clean, clippy `Finished dev profile` with no warnings,
`cargo test -q` → **189 passed, 0 failed, 3 ignored** (unit/doc), 22 ignored (`tests/live.rs`), 2 passed (example).
`cargo test --lib profiles` → 19 passed, identical over three consecutive runs (the click tests are not flaky).

## Left open

- No wiring: `ui/app.rs` still shows `ConnectForm`. N-19 must call `set_profiles` after a save/delete,
  `set_error(..)` for keychain/connect failures, read the password from the keychain for `Connect`,
  `secrets::set_password` only when `Save.password` is `Some`, and `secrets::delete_password` on `Delete`.
- `ProfileAction` keeps `Clone` and `PartialEq` (used by the tests and by `app.rs` routing); only the derived
  `Debug` was dropped.
- AC2 (row layout) and AC8 (`set_error` text under the list) stay drawing-only and untested, per the review.

KANBAN-DONE N-17
