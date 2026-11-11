# A-06 review: test-coverage (r1)

Checked `git diff build...HEAD` (only `src/sql/readonly.rs`); `cargo test -q` passes. No bundled diagnostic scripts exist in `src`.

Every acceptance word has an assertion on the exact message, so removing any of the 11 added denied words, the dotted-proc check, or the `DEADLOCK_PRIORITY` removal makes a test fail:
- WAITFOR, WHILE, GOTO, RAISERROR, THROW, ADD, OPEN, REVERT: `control_flow_and_server_escapes_are_refused`
- REPEATABLEREAD, READCOMMITTEDLOCK, QUERYTRACEON: `locking_and_trace_hints_are_refused`
- the dotted EXEC cases, including the extra `sys.` form: `exec_with_a_dotted_proc_name_is_refused`
- `SET DEADLOCK_PRIORITY HIGH`: `deadlock_priority_is_refused`

Findings (minor, non-blocking):
- src/sql/readonly.rs:~689 `ADD` is refused wherever it appears, and `OPEN` and `THROW` are common column names. No test shows that `[open]`, `"add"` or a `'throw'` string literal still pass. The generic quoted-name test only covers older words. A positive case would pin that the new words are not refused inside quotes.
- src/sql/readonly.rs:~700 `exec_with_a_dotted_proc_name_is_refused` has no positive counterpart. `EXEC sp_help dbo.t` (unquoted dotted argument) must stay allowed. A check that looked at the wrong token would pass every current test.
- src/sql/readonly.rs:~716 The `unknown_statement_starts_are_refused` cases moved from WAITFOR/OPEN to IF/RETURN. This keeps the start-gate covered, and the denied-word check now fires first for the old scripts, so nothing is lost.

VERDICT: accept
KANBAN-DONE A-06
