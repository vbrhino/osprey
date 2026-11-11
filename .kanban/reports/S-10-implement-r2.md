# S-10 implement r2

## Changed
- `src/ui/app/connection.rs`:
  - typed session password dropped on connect failure, on profile delete, and on a save that carries a password (no stale/wrong password stuck until restart)
  - delete closes the prompt when it belongs to the deleted profile
  - `answer_password` clears the stale keychain error in the status line
  - flattened the nested match in `open_connection`
- `src/ui/password_prompt.rs`: dropped unused `PartialEq` on `PromptAction`.
- `src/ui/app/tests/connection.rs`: new tests — Esc connects/stores nothing; working keychain never opens the prompt; delete/save/failed connect drop the typed password.

## Not changed
- Review finding "`Id::unique` mints a new id every frame": false. `Id::unique` is a deterministic hash (`Id::new` is the deprecated one; clippy `-D warnings` rejects it). Same pattern as the other modals.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1042 passed).

## Open
- Prompt widget Enter/Esc mapping is drawing code, not unit-tested.

KANBAN-DONE S-10
