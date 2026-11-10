# N-17 — implement report (r3)

## Changed files

- `src/ui/profiles.rs` only — commit `6e94327` (on top of `b5a039e`, `66df61b`). Public surface unchanged.

## Architecture review (r2: accept, minor finding taken)

- `open_form` doc said "without a delete confirmation" while it takes `confirm_delete` and `ask_delete` calls it
  with `true`. Now: "Open the form on the selected profile, asking that name be confirmed when told to."

## Test-coverage review (r2: rework, both findings taken)

Four tests added, all driving the public `show` through headless frames (`frame`/`click`/`center`/`press`
helpers; `press` now builds on a separate `center` helper, plus a `saved(id, name)` fixture):

| test | bug it catches |
|---|---|
| `connect_asks_for_the_selected_profile` | `Connect` with nothing selected, and `Connect` taking the first profile instead of the selected one (two profiles, the second selected) |
| `a_double_click_on_a_row_connects_it` | a dropped `double_clicked()` branch — the first click frame asserts `None`, the second gives `Connect(profile)` |
| `delete_confirms_on_the_open_form_and_keeps_its_fields` | `ask_delete` going back to `open_form(true)`: the form is renamed in the test, and after `Delete` it must still hold `renamed` with `confirm_delete` set |
| `delete_stays_off_while_another_profiles_form_is_open` | the `form_on_selection` guard dropped: with `New` open and a profile selected, `Delete` must do nothing and leave `confirm_delete` false |

Each was verified by mutation — the new tests fail on exactly the bug they name:

| mutation | result |
|---|---|
| `connect = self.profiles.first().cloned()` | `connect_asks_for_the_selected_profile` FAILED |
| `double_clicked()` branch removed | `a_double_click_on_a_row_connects_it` FAILED |
| `ask_delete` → `self.open_form(true)` | `delete_confirms_on_the_open_form_and_keeps_its_fields` FAILED |
| `selected_exists && (!form_open \|\| form_on_selection)` → `selected_exists` | `delete_stays_off_while_another_profiles_form_is_open` FAILED |

`src/ui/profiles.rs` now holds 15 tests; AC2's action half (Connect button and double-click) is covered, only
its drawing half (row layout, `set_error` text) stays exempt.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: `cargo fmt --check` clean, clippy `Finished dev profile` with no warnings,
`cargo test -q` → **193 passed, 0 failed, 3 ignored** (unit/doc), 22 ignored (`tests/live.rs`), 2 passed (example).
`cargo test --lib ui::profiles` → 15 passed, identical over three consecutive runs (the click tests are not flaky).

## Left open

- No wiring: `ui/app.rs` still shows `ConnectForm`. N-19 must call `set_profiles` after a save/delete,
  `set_error(..)` for keychain/connect failures, read the password from the keychain for `Connect`,
  `secrets::set_password` only when `Save.password` is `Some`, and `secrets::delete_password` on `Delete`.
- Untested by design (drawing only): the row's `name · env · RO` layout and the `set_error` line under the list.

KANBAN-DONE N-17
