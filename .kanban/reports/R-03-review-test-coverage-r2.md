# R-03 review — test-coverage (r2)

Ran: `cargo test -q with_env` → 1 passed.

r1 findings:
- keychain not proven used — fixed: counting keychain; startup asserts 0 reads, then `save`/`delete` assert exactly 1 write and 1 delete on the injected fns. Fails if `with_env` ignores `keychain`.
- store not proven used — fixed: in-memory store seeded with a profile, `get_by_label("seed")` fails if the default/other store is used.
- Remaining r1 items (theme/repaint, `App::new` failed-store path) were minor/optional; no new defect from the fix (statics are used by this single test only).

No new defects.

VERDICT: accept

KANBAN-DONE R-03
