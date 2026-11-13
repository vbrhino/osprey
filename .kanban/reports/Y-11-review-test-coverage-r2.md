# Y-11 review — test-coverage (r2)

`cargo test -q` passes (1554 passed, 0 failed).

r1 findings:

- Checkbox wiring — fixed. `the_save_checkbox_decides_whether_the_prompt_asks_for_a_save` (tests/passwords.rs) clicks Connect through the UI with the box left checked, and again with the box clicked off. It asserts `save_when_open` for each.
- Unchecked via UI — fixed, by the same test.
- Locked vault at write time — fixed. `a_vault_locked_when_the_connection_opens_is_unlocked_once_and_then_written` asserts one unlock modal, the password in the vault afterwards, and the link still open.
- Keychain write error and OS branch — fixed. `a_failing_keychain_write_shows_in_the_status_line_and_keeps_the_connection` (tests/connection.rs) drives the OS-store prompt through the UI. It asserts the status line and the open link.
- `three_profiles_in_a_row_unlock_the_vault_once` — unchanged. It stays weak but is not a defect: it matches the acceptance criterion's wording.
- Live SQL — unchanged. The fake `Event::Connected` covers the handler.

The fix moved `save_when_open.remove` from the failure path into `close_link`. `a_failed_connect_stores_nothing_even_when_save_was_checked` asserts `save_when_open` is empty and still guards this. No new defect.

VERDICT: accept

KANBAN-DONE Y-11
