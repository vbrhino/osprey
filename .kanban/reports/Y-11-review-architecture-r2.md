# Y-11 review r2 — architecture

Re-review of r1 findings against 55bfed2.

- r1 #1 stale `save_when_open` flag: fixed. `close_link` (src/ui/app/connection.rs:268) now clears it; `connect_failed` goes through `close_link`, so the failure path is still covered. No new defect; test added for it.
- r1 #2 (checkbox with NO_KEYCHAIN) and #3 (store-name literals): cosmetic/taste, not required; unchanged, error is surfaced.

Rework delta is 1 line in src plus tests. fmt, clippy -D warnings, tests (1554 passed): green.

VERDICT: accept
KANBAN-DONE Y-11
