# S-10 implement r1

## Changed
- `src/ui/password_prompt.rs` (new): modal `Password for <profile>`, masked field, note `Not stored: no keychain on this system`; Enter = connect, Esc = cancel.
- `src/ui/mod.rs`: `pub mod password_prompt;`
- `src/ui/app.rs`: fields `password_prompt`, `session_passwords`; draw call.
- `src/ui/app/connection.rs`: keychain read failure opens the prompt (status keeps the reason); typed password kept in memory per profile id, used on reconnect before the keychain; `save` says `Password not stored: no keychain on this system` on keychain write failure (profile still saved); delete drops the session password.
- `src/ui/app/tests/connection.rs`: failing-keychain test extended (prompt, connect with typed password, reconnect without a prompt); save test expects the new message.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1039 passed).

## Open
- Prompt UI itself (Enter/Esc handling) is not unit-tested; app-side answer path is.

KANBAN-DONE S-10
