# X-01 review — test-coverage (r3)

Checked commit 0af1e76; secrets tests pass (8 passed).

Fixed:
- `remove` both-attempted: `a_failed_current_delete_still_removes_the_legacy_entry_and_reports_the_failure` — fails if `?` replaces the two calls; asserts Err and legacy entry gone.
- optional: `a_failed_legacy_delete_after_the_move_still_returns_the_password` — also covered.

No new defects in the added tests.

VERDICT: accept

KANBAN-DONE X-01
