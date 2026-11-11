# S-06 review r2 — test-coverage

fmt, clippy -D warnings, cargo test -q: clean (1006 passed).

Previous findings:
1. Headline: fixed — warn Disk now precedes bad Log; test fails for a first-at-warn headline.
2. `needs()`: no direct unit test; the live msdb test pins `needs SELECT` (split + "The " trim) and the server-state test pins `needs VIEW SERVER`. Fallback "needs access to the database" untested — taste, not a defect.
3. Worker: not-connected test added; read-only live test added. A non-permission query error -> `HealthFailed` is still untested (needs a live fault; minor).
4. assess branches: fixed (volumes/backups Err, "never", recovery Err).
5. Multi-volume least-free + mount order: fixed.
6. Log 95.0 -> Warn: fixed.
7. uptime/ago/empty volume: fixed (48 h edge not pinned; minor).
8. Restricted-login live: fixed (msdb deny names `needs SELECT`, Uptime/Log/Blocked still report).

No new defects introduced by the fixes.

VERDICT: accept

KANBAN-DONE S-06
