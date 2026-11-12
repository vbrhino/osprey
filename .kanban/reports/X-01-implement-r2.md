# X-01 implement r2

## Changed
- tests/live.rs: `mssql_ui_*` login/database/table names -> `osprey_*` (AC grep now clean apart from legacy consts, installer cleanup, their tests).
- src/store/db.rs: tests for absent legacy dir (no-op, `LEGACY_APP` literal) and a failed move (error names both dirs, unmoved files stay).
- src/store/secrets.rs: tests for current-wins-over-legacy, failed write keeps legacy entry, `LEGACY_SERVICE` literal.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` -> green (1465 passed).

## Open (judged, not changed)
- `open_default` still returns the error when the legacy move fails (brief: report via stderr and store error path); the app then runs on an in-memory store with the message shown.
- No installer shell test for the old-install cleanup (repo has no installer test harness); `bash -n install.sh` passes.
- live.rs test objects renamed: a server with leftover `mssql_ui_live*` objects from earlier runs keeps them.

KANBAN-DONE X-01
