# X-01 implement — round 3

Commit: 0af1e76 (on kanban/X-01, not pushed).

## Changed
- `src/store/secrets.rs` (tests only): `DeleteDenied` vault stub that refuses deletes under one service, plus
  - `a_failed_current_delete_still_removes_the_legacy_entry_and_reports_the_failure`: `remove` returns Err and the legacy entry is gone. Swapping the two deletes for `?` now fails this test.
  - `a_failed_legacy_delete_after_the_move_still_returns_the_password`: `read` returns `Some` and the password sits under `osprey` when the legacy delete fails (the optional item from the review).

No production code changed.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: fmt clean, clippy clean, all tests pass (lib: 1467 passed, 5 ignored; 0 failed in any target).

## Open
None.

KANBAN-DONE X-01
