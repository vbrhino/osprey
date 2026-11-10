# N-19 review — test-coverage — r2

Scope: r1 findings against `27c61eb`. `cargo fmt --check`, `clippy --all-targets -D warnings` clean; `cargo test -q --lib` 222 passed, 5 consecutive runs identical (shared fake-keychain statics use distinct ids per test; id 1 is seeded only by the fallback test, and the only other `Delete(1)` returns before the keychain — no parallel-test collision).

## r1 findings

| r1 finding | status | test |
|---|---|---|
| list reload after Save/Delete, startup load | fixed | `saving_a_profile_writes_its_row_and_lists_it_again`, `deleting_a_profile_removes_its_row_and_its_password`, `a_saved_profile_is_listed_when_the_app_starts` (assert drawn list) |
| `connect` with `id: Some`, `Ok(None)` → empty, keychain `Err` → error, nothing sent | fixed | `connecting_a_saved_profile_takes_its_password_from_the_keychain`, `a_keychain_that_fails_shows_the_reason_and_connects_nothing` (via `Keychain` fn-pointer seam) |
| `set_password` / `delete_password` and their errors; store-error branches | fixed | `saving_a_profile_with_a_password_writes_it_and_a_blank_field_leaves_it_alone`, `a_keychain_that_refuses_a_password_says_so_and_keeps_the_profile`, `deleting_…_and_its_password`, `saving_without_a_store_says_why_nothing_is_saved` |
| bar colour / `bar_text` | fixed | `the_bar_is_filled_with_the_environment_colour_of_the_connected_profile`, `the_bar_text_is_dark_on_the_light_environments_and_light_on_the_dark_ones` |
| bar: writable, no folder, server line, Disconnect | fixed | `a_writable_profile_without_a_folder_is_named_without_the_badge` |
| AC1 store fallback + message | fixed | `a_store_that_cannot_be_opened_falls_back_to_memory_and_says_so` (`open_store` takes the opener) |
| `record` failure → status | fixed | `a_query_that_cannot_be_recorded_says_so_and_still_runs` (now `history_error`) |
| `drain_events` clearing `connected` / error | fixed | `disconnecting_retires_the_connected_profile_and_the_failure_before_it`, plus `connected == None` asserts in the connect-failure and keychain-failure tests |
| keychain password reaches worker, not `app.connected` | fixed | `connecting_a_saved_profile_takes_its_password_from_the_keychain` |

## New in the fix

- `src/ui/app.rs` `delete` — fallback-store branch (`store_error` set → keychain untouched, `PASSWORD_NOT_TOUCHED` shown) has no test; only the Save half is covered by `a_fallback_store_leaves_the_keychain_of_the_real_store_alone`. Swapping the guard in `delete` alone would delete the on-disk profile's password unnoticed. Non-blocking: same guard and message as the tested Save path; add a `Delete(1)` with a seeded entry to that test when next touched.

VERDICT: accept

KANBAN-DONE N-19
