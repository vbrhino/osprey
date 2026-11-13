# Y-11 implement r1

## Changed
- `src/ui/password_prompt.rs`: checkbox `Save in <store>` (checked by default, absent without a store); `PromptAction::Connect(String, bool)`; `SAVE_IN` const.
- `src/ui/app/passwords.rs`: `save_offer()` (OS keychain / Osprey vault / none for session); `NOT_IN_VAULT` drops "edit the profile to save it there".
- `src/ui/app/connection.rs`: `answer_password` records the save wish in `save_when_open`; `save_typed_password` writes via `write_password` (error -> status line); `connect_failed` clears the wish.
- `src/ui/app/events.rs`: `Event::Connected` calls `save_typed_password` (write only after success).
- `src/ui/app.rs`: field `save_when_open: HashSet<i64>`.
- Tests: `src/ui/app/tests/passwords.rs` (5 new), `tests/connection.rs` (signature).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: all green (1551 passed).

## Open
- Kittests use fake workers (`Event::Connected`), not live SQL; live-ignored suites not run.
- Vault stays unlocked after the first unlock, so the write never needs a second master prompt (`write_password` still handles Locked via `AfterUnlock::Save`).

KANBAN-DONE Y-11
