# A-05 architecture review r1

Diff: `git diff build...HEAD` — src/db/worker.rs, tests/live.rs, tests/uat/sql.rs only. No Cargo.toml / lib.rs / mod.rs touched. fmt and clippy -D warnings clean.

- Scope holds: gate in `query` now runs `check_estimated_script` whenever `!plans.runs()`, independent of `guarded`; read-only gate for real runs unchanged.
- `check_estimated_script` returns `Result<(), String>` and drops the `Refused` import: private fn, no public signature changes, no extra abstraction.
- Threading untouched (refusal sent via existing `uplink` before any byte goes out; slot restored).

Findings: none actionable.

VERDICT: accept

KANBAN-DONE A-05
