# A-06 architecture review r1

Scope: `git diff build...HEAD` touches only `src/sql/readonly.rs`. fmt, clippy -D warnings and `cargo test -q` all pass (1048 passed).

Findings: none. The change is data-only (deny-list entries, DEADLOCK_PRIORITY removed from SET_OPTIONS) plus a 3-line dotted-name check in `check_proc`. No new abstractions, public signatures, modules or threading changes.

Notes (not defects):
- The `unknown_statement_starts_are_refused` cases were changed from WAITFOR/OPEN to IF/RETURN, since those words are now denied anywhere. Coverage of the unknown-start path is preserved.

VERDICT: accept

KANBAN-DONE A-06
