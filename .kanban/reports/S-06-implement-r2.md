# S-06 implement r2

## Changed (test-coverage findings; no production code change)
- `src/db/health.rs` tests: headline now proves most-severe-wins (warn disk before bad log); healthy headline is the least-free of several volumes and volumes list sorted; refused disk/backups (`disk n/a`, others stay); backup ages (never / h / d) and no judgement without a recovery model; uptime steps and zero-size volume; log boundary 95 → warn.
- `src/db/worker.rs`: test `Health` without a connection → `HealthFailed("not connected")`.
- `tests/live.rs`: read-only connection still gets Health; login with VIEW SERVER STATE but DENY on `msdb.dbo.backupset` → `Backups` = `n/a (needs SELECT)` while Uptime, Log, Blocked report (covers `needs()` offline-untestable path without testing the private helper; scratch login/user cleaned up).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1006 unit tests).
Live on 14330, all 47 live tests: pass.

## Open
- Finding 3 (non-permission query error → `HealthFailed`) has no test: no reliable way to provoke it on the test server.
- Finding 2/7: private helpers (`needs`, `uptime`, `ago`) are covered through `assess` and the live test, not directly, per the no-private-helper-tests rule.

KANBAN-DONE S-06
