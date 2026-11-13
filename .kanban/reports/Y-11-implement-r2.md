# Y-11 implement r2 (review rework)

## Changed
- `src/ui/app/connection.rs`: `close_link` clears `save_when_open` (stale flag after a link closed before Connected; `connect_failed` goes through it).
- `src/ui/app/tests/passwords.rs`: checkbox -> `save_when_open` via the UI (checked / clicked off); vault locked at connect time unlocks once, then writes.
- `src/ui/app/tests/connection.rs`: failing keychain write (Os offer) shows `PASSWORD_NOT_STORED`, connection stays open.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1554 passed).

## Open
- Kittests use fake workers, not live SQL.
- `three_profiles_in_a_row...` test unchanged (reviewer called it weak; overlaps unlock tests).

KANBAN-DONE Y-11
