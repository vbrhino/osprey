# Y-32 — implement report (r1)

Branch `kanban/Y-32`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-32`.
Commits: `7905b5b` (behaviour), `2b5e3b4` (tests).

## What changed

| File | Change |
|---|---|
| `src/store/settings.rs` | `Preferences.reconnect_at_start` (default on) under `app_settings` key `reconnect_at_start`, read/written by `preferences()` / `set_preferences()`. New `Store::open_profiles()` / `Store::set_open_profiles()` over the `app_settings` key `open_profiles` (comma-separated ids; unreadable parts dropped, empty list = closed without a connection). |
| `src/ui/app/view.rs` | `Preferences` ▸ `Start` ▸ `Reconnect at start` checkbox (`START`, `RECONNECT_AT_START`, `show_start_preferences`), saved through the same `save_preferences` path as the other groups. |
| `src/ui/app/connection.rs` | `App::reconnect_at_start` — reads `open_profiles`, opens each saved profile whose password is stored (`password_is_stored`, the same `read_password` the connect path uses, without opening its prompt) or that needs none; one attempt each, in the stored order. `App::save_open_profiles` — writes the ids of the links the app holds. |
| `src/ui/app.rs` | `with_worker` calls `reconnect_at_start` after `reload_profiles` (so `App::new`, `with_env` and the test constructors all take the same path); `on_exit` calls `save_open_profiles` beside `save_tabs`. |
| `src/ui/profiles.rs` | `ProfileForm`: when the environment changes to `Production` and the profile has no id, `read_only` is ticked. A saved profile is never touched. |

Tests: `src/ui/app/tests/reconnect.rs` (4), `src/ui/app/tests/readonly_default.rs` (1 kittest),
`src/ui/app/tests/preferences.rs` (+1), `src/store/settings.rs` (+1), `src/ui/app/tests/mod.rs`
(module + menu constants).

## Acceptance criteria

- new profile switched to `Production` shows `Read only` ticked; unticking it and saving keeps it
  off; editing an existing writable `Production` profile leaves it writable —
  `a_new_profile_switched_to_production_is_read_only_again_and_a_saved_one_keeps_its_choice`
  (verified to fail when the re-tick is removed).
- two open connections come back on a new App on the same store, one `Connect` each; a profile
  without a stored password stays closed and no prompt opens —
  `a_restart_reopens_the_connections_it_left_open_and_asks_nothing_for_the_one_without_a_password`
- `Reconnect at start` off → nothing connects, no thread started —
  `reconnect_at_start_off_comes_up_without_any_connection`
- a failing reconnect lands in `connect_error` (shown under the profile row by `conn_tree`) and is
  asked once — `a_reconnect_that_fails_is_shown_under_its_profile_and_tried_once`
- plus: the exit writes the connections that are still open
  (`on_exit_writes_the_connections_that_are_still_open`), the `Start` entry writes the one setting
  the next start reads, and `open_profiles` round-trips.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — clippy clean, 1725 lib tests + 3 + 3 + 2 + 7 + 16 integration tests pass, 0 failed.

The card touches no query, so the live SQL suite is not required; it was run anyway as a safety
net and passed: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 … cargo test --test live --
--ignored --test-threads=1` → 108 passed, 0 failed. The release-only sort test stays `#[ignore]`d
and was not touched.

## Decisions and what is left open

- **Skip rule**: the card's AC says a profile *without a stored password* is not connected; the
  brief's parenthetical says "skip a profile whose password lookup would prompt". For the OS
  keychain those differ: a missing entry is `Lookup::Found(None)` and a manual connect sends an
  empty password without prompting. The AC was followed — a reconnect only runs when the store
  holds a password or the profile needs none, so a start never sends an empty password a server
  would refuse (and never risks an NTLM lockout).
- **No tab churn**: the reconnect goes through `open_connection` (the path `connect` takes) without
  `focus_link`, because the tabs the store saved already name their connection; `connect` would add
  a tab per extra connection at start.
- The list is written on exit only (like the card says), not on every connect/disconnect: a window
  that dies without an exit keeps its tabs but not its connections.
- Nothing in the README was changed (outside the card's boundaries); it still says only that a
  profile "can be marked read-only".

KANBAN-DONE Y-32
