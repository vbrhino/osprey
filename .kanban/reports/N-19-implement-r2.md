# N-19 — implement report (r2)

## Changed file

`src/ui/app.rs` only — commit `27c61eb` (on top of `e23fdf2`). `src/ui/connect.rs` untouched in this round.

## code-guidelines (r1: rework)

| finding | what I did |
|---|---|
| `show_connection` cloned `session.server` and `connected` every frame | now `self.session.server.as_deref()` and `self.connected.as_ref()`; the frame closure only reads them, `self.send(Command::Disconnect)` follows it. No `String`/`Profile` allocation per repaint |
| `record` cloned the `DbKey` per run | `self.session.context.as_ref()`, `record_query(key, …)` takes the borrow |
| `connect` cloned the whole profile | the profile is moved into `connected` (password cleared) and only its `cfg` is cloned for the worker |

## architecture (r1: accept, three findings taken)

| finding | what I did |
|---|---|
| in-memory store ids collide with keychain accounts | `save` and `delete` only touch the keychain while `store_error` is `None` (the store is the file on disk). A typed password in the fallback state is not written and the manager says `the password is not touched: the store is not the file on disk`; a delete leaves the entry of the on-disk profile alone. Proven by `a_fallback_store_leaves_the_keychain_of_the_real_store_alone` (seeds `profile-1`, saves with a password, asserts the entry still holds `the real password`) |
| `record` overloading `store_error` | new field `history_error`; `record` writes `history is not saved: <error>` there, `store_error` stays "why the store is not the file on disk" (and is the keychain gate). `show_status` draws both in red |
| `on_exit_ends_the_db_thread` opened the real store | the test builds the app with `worker::spawn(…)` + `Store::open_in_memory()`; `App::new` is out of the tests, `cargo test` no longer creates or migrates `<data dir>/mssql-ui/store.sqlite3` |

## test-coverage (r1: rework)

Seam: `App` holds a private `Keychain { password, set_password, delete_password }` of `fn` pointers;
`App::new`/`with_worker` install the OS keychain (`secrets::*`), every test installs a fake backed by
`static KEYCHAIN: Mutex<BTreeMap<i64, String>>` plus `static BROKEN: Mutex<Vec<i64>>` for the ids it
wants refused. No test reaches this machine's keychain any more — including the ones that did not
before. (`keyring::mock` is not reachable: `keyring` 4.2.0 re-exports only `Error`/`Result` from
`keyring-core`, and enabling that feature would mean editing `Cargo.toml`, which the card forbids.)

| finding | test | mutation that the test catches |
|---|---|---|
| list reload untested | `saving_a_profile_writes_its_row_and_lists_it_again`, `deleting_a_profile_removes_its_row_and_its_password` (name appears in / disappears from the drawn `Connections` window) | `self.reload_profiles()` dropped from `save` → 3 tests FAILED; from `delete` → delete test FAILED |
| profiles not read at startup | `a_saved_profile_is_listed_when_the_app_starts` | `app.reload_profiles()` dropped from `with_worker` → FAILED |
| `id: Some` connect path never exercised | `connecting_a_saved_profile_takes_its_password_from_the_keychain` (entry → sent cfg carries `secret`, `app.connected` empty; missing entry → empty password) | `Ok(_) => String::new()` → FAILED |
| keychain `Err` on connect | `a_keychain_that_fails_shows_the_reason_and_connects_nothing` (nothing sent, `connected` stays `None`, reason drawn) | `Err(…) => { set_error; String::new() }` (send anyway) → FAILED |
| `set_password` when `Some`, untouched field leaves it alone | `saving_a_profile_with_a_password_writes_it_and_a_blank_field_leaves_it_alone` | `set_password` dropped → FAILED; blank field writing `""` → FAILED |
| keychain error on save/delete via `set_error` | `a_keychain_that_refuses_a_password_says_so_and_keeps_the_profile` (row saved and listed, `keychain: cannot unlock the keychain` shown, nothing stored) | error swallowed → FAILED |
| store-error branches | `saving_without_a_store_says_why_nothing_is_saved` (Save and Delete both show the store's reason) | guard's `set_error` dropped → FAILED |
| bar colour untested | `the_bar_is_filled_with_the_environment_colour_of_the_connected_profile` (a `Rect` filled with `environment_color(Production)`), `the_bar_text_is_dark_on_the_light_environments_and_light_on_the_dark_ones` (pure `bar_text` over `Environment::ALL`) | fill → `panel_fill` → FAILED; contrast branch inverted → FAILED |
| bar only tested read-only, with a folder | `a_writable_profile_without_a_folder_is_named_without_the_badge` (`example · acc`, no `READ ONLY`, server line and `Disconnect` present) | `if profile.cfg.read_only` → `if true` → FAILED |
| AC1 fallback + message untested | `a_store_that_cannot_be_opened_falls_back_to_memory_and_says_so` — `open_store` now takes the opener (`open_store(Store::open_default)`), the test passes a failing opener and `Store::open_in_memory` as the good one | fallback dropped (`None` store) → FAILED |
| `record` failure → status untested | `a_query_that_cannot_be_recorded_says_so_and_still_runs` (`DROP TABLE history`, then the message in `history_error` and in the drawn status, and the query still goes out) | `history_error` assignment dropped → FAILED |
| `drain_events` clearing `connected` / the error | `disconnecting_retires_the_connected_profile_and_the_failure_before_it`, plus `connected == None` asserted in `a_connect_failure_shows_in_the_manager_and_a_connect_clears_it` and in the keychain-failure test | `Disconnected` keeping `connected` → FAILED; keeping the error → FAILED; `ConnectFailed` keeping `connected` → FAILED |
| password AC with a real keychain password | in `connecting_a_saved_profile_takes_its_password_from_the_keychain`: the sent `cfg` carries `secret`, `app.connected.cfg.password` is empty | — |

All 20 mutations above were run and each failed exactly the test named; the suite is otherwise
unchanged. `src/ui/app::tests` now holds 27 tests.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: `cargo fmt --check` clean, clippy `Finished dev profile` with no warnings,
`cargo test -q` → **222 passed, 0 failed, 3 ignored** (lib+doc), 22 ignored (`tests/live.rs`), 2 passed
(example). `cargo test --lib ui::app` → 27 passed, identical over three consecutive runs. No server
contacted; no real keychain touched.

## Left open

- `App::new` itself is no longer exercised by any test (it opens this machine's store); its two parts
  are covered separately: `open_store` through the opener seam, the rest by `with_worker`.
- The `Disconnected`-clears-`connected` and `ConnectFailed`-clears-`connected` asserts read the
  private field, because the bar is hidden while no connection is open — the drawn half is only the
  manager error.
- `Keychain` is a private struct of three `fn` pointers, added only to make the keychain paths
  testable; if the board prefers no seam, the alternative is keychain tests that write to this
  machine's keychain (the N-12 card ignores those).
- Explorer and history panel remain N-20: nothing reads `history` or `favorite_tables` yet.

KANBAN-DONE N-19
