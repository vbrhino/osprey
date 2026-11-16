# Z-01 review — test-coverage, round 2

Re-review of commit c721967 against the round-1 findings. `cargo test -q`: green (1640 passed).

1. No-retry criterion — fixed.
   - `a_refused_login_opens_no_connection_and_is_never_retried` (tests/connection.rs): one Connect, then ConnectFailed, then three `poll_health` calls past 60 s. It asserts no command and no new worker.
   - `a_refused_windows_test_dials_once` (tests/test_connection.rs): a real refusing listener, one click, 30 more frames, exactly one accepted connection.

2. Password and None auth — fixed. Both cases compare the full `AuthMethod::sql_server("app","pw")` debug text, and `Auth::None` now has its own test.

3. Hint absent under SQL login — fixed. The form test asserts `DOMAIN\user` is not drawn before Windows is picked.

4. Import conflict (also raised in round 1) — fixed. `replacing_a_profile_with_a_windows_one_drops_the_stored_password` covers a same-name import that differs only in authentication.

No new defects from the fix. The `profiles.rs` choices refactor (a pair of auth and label) is covered by the existing form tests.

VERDICT: accept

KANBAN-DONE Z-01
