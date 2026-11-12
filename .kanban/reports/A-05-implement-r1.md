# A-05 implement r1

## Changed
- `src/db/worker.rs`: `query` applies `check_estimated_script` for every estimated plan, guarded or not; `check_estimated_script` returns `String` (message no longer carries the "read-only connection:" prefix, wrong on a writable connection).
- `tests/live.rs`: live test now covers read-only and writable connections (script refused, `#planned` never created).
- `tests/uat/sql.rs`: UAT on a writable Production profile: Explain of `SET SHOWPLAN_XML OFF`/`GO`/`SELECT @@SPID` shows the refusal.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green. Live `estimated` (4) and UAT (1) against 14330: pass.

## Open
None.

KANBAN-DONE A-05
